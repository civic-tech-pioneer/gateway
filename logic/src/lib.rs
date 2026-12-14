//! The gateway: sends a scoped caller's request over `wasi:http` with the route's credential
//! filled from the vault at that call, and forwards the response; the page-only `routes`
//! (TECHNICAL 2, 4, 6).
wit_bindgen::generate!({ path: "../wit", world: "gateway", generate_all });

mod rules;

use exports::mods::gateway::{routes, send};
use mods::vault::read;
use rules::{Scope, Target, Template};
use std::collections::BTreeMap;
use wasi::http::types::{ErrorCode, Fields, Method, Request, Response, Scheme};
use watane::host::{caller, state};
use wit_bindgen::rt::async_support::spawn_local;

struct Mod;

const ROUTES: &str = "routes";

/// One stored route: the header and the value template of a host (TECHNICAL 3, "State").
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
struct Stored {
    header: String,
    value: String,
}

type Routes = BTreeMap<String, Stored>;

fn load_routes() -> Routes {
    state::get(ROUTES)
        .expect("state get")
        .and_then(|bytes| serde_json::from_slice(&bytes).ok())
        .unwrap_or_default()
}

fn save_routes(routes: &Routes) {
    state::put(
        ROUTES,
        &serde_json::to_vec(routes).expect("a map of strings encodes"),
    )
    .expect("state put");
}

/// A request that passed steps 1 to 3 of TECHNICAL 4: where it goes, and the route of its host.
#[derive(Debug)]
struct Plan {
    target: Target,
    route: Option<Stored>,
}

fn pairs(headers: &[send::Header]) -> Vec<(String, Vec<u8>)> {
    headers
        .iter()
        .map(|h| (h.name.clone(), h.value.clone()))
        .collect()
}

/// Steps 1 to 3 of `send` (TECHNICAL 4): the URL, then the caller's scope, then the request
/// checks with the route of the host (F-REQ-4).
fn plan(request: &send::Request, scope: &Scope, routes: &Routes) -> Result<Plan, send::Error> {
    let target = rules::read_url(&request.url).ok_or(send::Error::BadRequest)?;
    if !scope.covers(&target.key) {
        return Err(send::Error::NotInScope);
    }
    let route = routes.get(&target.key).cloned();
    rules::check_request(
        &request.method,
        &pairs(&request.headers),
        request.body.len(),
        route.as_ref().map(|r| r.header.as_str()),
    )
    .map_err(|()| send::Error::BadRequest)?;
    Ok(Plan { target, route })
}

/// Step 5 of `send`: the credential of a route from the vault's answers for its keys, in
/// template order. The first refusal decides (F-ERR-1, F-ERR-2).
fn credential(
    template: &Template,
    answers: &BTreeMap<String, Result<String, read::Error>>,
) -> Result<Vec<u8>, send::Error> {
    for key in template.keys() {
        match answers.get(key) {
            Some(Ok(_)) => {}
            Some(Err(read::Error::NotInScope)) => return Err(send::Error::VaultUnavailable),
            Some(Err(read::Error::NotFound | read::Error::BadKey)) | None => {
                return Err(send::Error::MissingCredential);
            }
        }
    }
    template
        .fill(|key| match answers.get(key) {
            Some(Ok(value)) => value.clone(),
            _ => String::new(),
        })
        .ok_or(send::Error::MissingCredential)
}

/// The headers that leave: the caller's, then the route's header with its credential (F-SEND-2,
/// F-SEND-3).
fn outgoing(
    caller_headers: &[send::Header],
    route: Option<(&str, Vec<u8>)>,
) -> Vec<(String, Vec<u8>)> {
    let mut headers = pairs(caller_headers);
    if let Some((name, value)) = route {
        headers.push((name.to_owned(), value));
    }
    headers
}

fn method(text: &str) -> Method {
    match text {
        "GET" => Method::Get,
        "HEAD" => Method::Head,
        "POST" => Method::Post,
        "PUT" => Method::Put,
        "DELETE" => Method::Delete,
        "CONNECT" => Method::Connect,
        "OPTIONS" => Method::Options,
        "TRACE" => Method::Trace,
        "PATCH" => Method::Patch,
        other => Method::Other(other.to_owned()),
    }
}

/// Reads the vault for each key of a route's template; each key once.
async fn vault_answers(template: &Template) -> BTreeMap<String, Result<String, read::Error>> {
    let mut answers = BTreeMap::new();
    for key in template.keys() {
        if !answers.contains_key(key) {
            let answer = read::get(key.to_owned()).await;
            let refused = answer.is_err();
            answers.insert(key.to_owned(), answer);
            if refused {
                break;
            }
        }
    }
    answers
}

/// The upstream's answer before its body is read: kept apart from `buffer` so a streamed
/// `send` can forward the body as it arrives (TECHNICAL 4, 7).
struct Forwarded {
    status: u16,
    headers: Vec<(String, Vec<u8>)>,
    body: wit_bindgen::rt::async_support::StreamReader<u8>,
    trailers: wit_bindgen::rt::async_support::FutureReader<Result<Option<Fields>, ErrorCode>>,
}

/// Step 6 of `send`: the request over `wasi:http`, its authority the host key read in step 1.
async fn forward(
    target: &Target,
    verb: &str,
    fields: Fields,
    body: Vec<u8>,
) -> Result<Forwarded, send::Error> {
    let (trailers_writer, trailers) = wit_future::new(|| Ok(None));
    drop(trailers_writer);
    let contents = if body.is_empty() {
        None
    } else {
        let (mut writer, reader) = wit_stream::new::<u8>();
        drop(spawn_local(async move {
            let _ = writer.write_all(body).await;
        }));
        Some(reader)
    };
    let (request, _sent) = Request::new(fields, contents, trailers, None);
    let fail = |_| send::Error::UpstreamFailure;
    request.set_method(&method(verb)).map_err(fail)?;
    request.set_scheme(Some(&Scheme::Https)).map_err(fail)?;
    request.set_authority(Some(&target.key)).map_err(fail)?;
    request
        .set_path_with_query(Some(&target.path))
        .map_err(fail)?;
    let response = wasi::http::client::send(request)
        .await
        .map_err(|_| send::Error::UpstreamFailure)?;
    let status = response.get_status_code();
    let headers = rules::forwarded_headers(response.get_headers().copy_all());
    let (done_writer, done) = wit_future::new(|| Ok(()));
    drop(done_writer);
    let (body, trailers) = Response::consume_body(response, done);
    Ok(Forwarded {
        status,
        headers,
        body,
        trailers,
    })
}

/// Step 7 of `send`: the whole body, at most 1 MiB, and a clean end (F-SEND-4, F-ERR-3).
async fn buffer(forwarded: Forwarded) -> Result<send::Response, send::Error> {
    let Forwarded {
        status,
        headers,
        mut body,
        trailers,
    } = forwarded;
    let mut bytes = Vec::new();
    loop {
        let (result, chunk) = body.read(Vec::with_capacity(64 * 1024)).await;
        bytes.extend_from_slice(&chunk);
        if bytes.len() > rules::MAX_BODY {
            return Err(send::Error::UpstreamFailure);
        }
        if !matches!(result, wit_bindgen::StreamResult::Complete(_)) {
            break;
        }
    }
    drop(body);
    ended(trailers.await)?;
    Ok(send::Response {
        status,
        headers: headers
            .into_iter()
            .map(|(name, value)| send::Header { name, value })
            .collect(),
        body: bytes,
    })
}

/// The upstream's end: a failed read or trailer is upstream-failure (TECHNICAL 4). The future
/// awaits to its payload (wit-bindgen 0.63), so this one `Result` is every error layer there is.
fn ended(trailers: Result<Option<Fields>, ErrorCode>) -> Result<(), send::Error> {
    trailers.map(drop).map_err(|_| send::Error::UpstreamFailure)
}

impl send::Guest for Mod {
    async fn send(request: send::Request) -> Result<send::Response, send::Error> {
        // The scope of this call decides (F-SCOPE-4); a page or an agent has none (F-SCOPE-3).
        let scope = Scope::parse(
            caller::request_scope()
                .expect("caller request scope")
                .as_deref(),
        );
        let plan = plan(&request, &scope, &load_routes())?;
        // Step 4: the caller's headers as watane takes them; a refused one is the caller's.
        Fields::from_list(&pairs(&request.headers)).map_err(|_| send::Error::BadRequest)?;
        // Step 5: the credential, read from the vault at this call (F-ROUTE-4).
        let route = match &plan.route {
            Some(route) => {
                let template =
                    Template::parse(&route.value).ok_or(send::Error::MissingCredential)?;
                let value = credential(&template, &vault_answers(&template).await)?;
                Some((route.header.as_str(), value))
            }
            None => None,
        };
        // watane refusing the route's header is not the caller's fault (TECHNICAL 4 step 5).
        let fields = Fields::from_list(&outgoing(&request.headers, route))
            .map_err(|_| send::Error::UpstreamFailure)?;
        let forwarded = forward(&plan.target, &request.method, fields, request.body).await?;
        buffer(forwarded).await
    }
}

/// The routes functions answer only the gateway's own page (F-ROUTE-5).
fn page_only() -> Result<(), routes::RouteError> {
    is_page(&caller::who().expect("caller who"))
        .then_some(())
        .ok_or(routes::RouteError::NotPage)
}

fn is_page(who: &str) -> bool {
    who == "page"
}

/// The checks of `routes.put` (F-ROUTE-1): the host key it is stored under.
fn checked_route(route: &routes::Route) -> Result<String, routes::RouteError> {
    let host = rules::host_key(&route.host).ok_or(routes::RouteError::BadHost)?;
    if !rules::route_header_ok(&route.header) {
        return Err(routes::RouteError::BadHeader);
    }
    Template::parse(&route.value).ok_or(routes::RouteError::BadValue)?;
    Ok(host)
}

/// `routes.put` on the routes: one route per host, a new one replaces it (F-ROUTE-2). Only the
/// template is kept, never a value from the vault (F-SECRET-2).
fn put_route(all: &mut Routes, route: routes::Route) -> Result<(), routes::RouteError> {
    let host = checked_route(&route)?;
    all.insert(
        host,
        Stored {
            header: route.header,
            value: route.value,
        },
    );
    Ok(())
}

impl routes::Guest for Mod {
    async fn list() -> Result<Vec<routes::Route>, routes::RouteError> {
        page_only()?;
        Ok(load_routes()
            .into_iter()
            .map(|(host, stored)| routes::Route {
                host,
                header: stored.header,
                value: stored.value,
            })
            .collect())
    }

    async fn put(route: routes::Route) -> Result<(), routes::RouteError> {
        page_only()?;
        let mut all = load_routes();
        put_route(&mut all, route)?;
        save_routes(&all);
        Ok(())
    }

    async fn remove(host: String) -> Result<bool, routes::RouteError> {
        page_only()?;
        let host = rules::host_key(&host).ok_or(routes::RouteError::BadHost)?;
        let mut all = load_routes();
        let had = all.remove(&host).is_some();
        if had {
            save_routes(&all);
        }
        Ok(had)
    }
}

export!(Mod);

#[cfg(test)]
mod tests {
    use super::*;

    fn request(url: &str, headers: &[(&str, &str)]) -> send::Request {
        send::Request {
            method: "GET".into(),
            url: url.into(),
            headers: headers
                .iter()
                .map(|(name, value)| send::Header {
                    name: (*name).into(),
                    value: value.as_bytes().to_vec(),
                })
                .collect(),
            body: Vec::new(),
        }
    }

    fn routes() -> Routes {
        Routes::from([(
            "api.example.test".to_string(),
            Stored {
                header: "X-Api-Key".into(),
                value: "{example.key}".into(),
            },
        )])
    }

    fn scope() -> Scope {
        Scope::parse(Some("api.example.test plain.example.test"))
    }

    /// F-SCOPE-2, F-SCOPE-3: a host out of scope, or no scope, is not-in-scope.
    #[test]
    fn f_scope_2_out_of_scope() {
        let out = plan(&request("https://other.test/", &[]), &scope(), &routes());
        assert!(matches!(out, Err(send::Error::NotInScope)));
        let none = plan(
            &request("https://api.example.test/", &[]),
            &Scope::parse(None),
            &routes(),
        );
        assert!(matches!(none, Err(send::Error::NotInScope)));
    }

    /// F-REQ-4: a bad URL before the scope; the scope before the headers.
    #[test]
    fn f_req_4_order_of_checks() {
        let bad_url = plan(
            &request("http://other.test/", &[]),
            &Scope::default(),
            &routes(),
        );
        assert!(matches!(bad_url, Err(send::Error::BadRequest)));
        let out_with_bad_header = plan(
            &request("https://other.test/", &[("Authorization", "x")]),
            &scope(),
            &routes(),
        );
        assert!(matches!(out_with_bad_header, Err(send::Error::NotInScope)));
    }

    /// F-REQ-2: the caller's own credential header, or the route's header, is bad-request.
    #[test]
    fn f_req_2_caller_credential_headers() {
        for header in [
            "Authorization",
            "cookie",
            "Proxy-Authorization",
            "x-api-key",
        ] {
            let out = plan(
                &request("https://api.example.test/", &[(header, "spoof")]),
                &scope(),
                &routes(),
            );
            assert!(matches!(out, Err(send::Error::BadRequest)), "{header}");
        }
        // The route's header is the route's only on its own host.
        let plain = plan(
            &request("https://plain.example.test/", &[("X-Api-Key", "mine")]),
            &scope(),
            &routes(),
        );
        assert!(plain.is_ok());
    }

    /// F-SEND-1, F-SEND-3: a scoped request goes to its host; no route, no credential.
    #[test]
    fn f_send_1_plans_scoped_requests() {
        let routed = plan(
            &request("https://API.example.test:443/v1", &[]),
            &scope(),
            &routes(),
        )
        .unwrap();
        assert_eq!(routed.target.key, "api.example.test");
        assert_eq!(routed.target.path, "/v1");
        assert_eq!(routed.route.unwrap().header, "X-Api-Key");
        let plain = plan(
            &request("https://plain.example.test/", &[]),
            &scope(),
            &routes(),
        )
        .unwrap();
        assert!(plain.route.is_none());
        let headers = [send::Header {
            name: "Accept".into(),
            value: b"*/*".to_vec(),
        }];
        assert_eq!(
            outgoing(&headers, None),
            vec![("Accept".to_string(), b"*/*".to_vec())]
        );
    }

    /// F-SEND-2: the route's header leaves with the credential filled from the vault.
    #[test]
    fn f_send_2_credential_added() {
        let template = Template::parse("Bearer {jev.key}").unwrap();
        let answers = BTreeMap::from([("jev.key".to_string(), Ok("secret-1".to_string()))]);
        let value = credential(&template, &answers).unwrap();
        let headers = [send::Header {
            name: "Accept".into(),
            value: b"*/*".to_vec(),
        }];
        assert_eq!(
            outgoing(&headers, Some(("Authorization", value))),
            vec![
                ("Accept".to_string(), b"*/*".to_vec()),
                ("Authorization".to_string(), b"Bearer secret-1".to_vec()),
            ]
        );
    }

    /// F-ERR-1, F-ERR-2: the vault's refusals map to the gateway's errors.
    #[test]
    fn f_err_1_vault_refusals() {
        let template = Template::parse("{a}{b}").unwrap();
        let answer = |a: Result<String, read::Error>| {
            credential(
                &template,
                &BTreeMap::from([("a".to_string(), a), ("b".to_string(), Ok("y".into()))]),
            )
        };
        assert!(matches!(
            answer(Err(read::Error::NotFound)),
            Err(send::Error::MissingCredential)
        ));
        assert!(matches!(
            answer(Err(read::Error::BadKey)),
            Err(send::Error::MissingCredential)
        ));
        assert!(matches!(
            answer(Err(read::Error::NotInScope)),
            Err(send::Error::VaultUnavailable)
        ));
        // F-ERR-1: a value that cannot be a header value.
        assert!(matches!(
            answer(Ok("x\r\nEvil: 1".into())),
            Err(send::Error::MissingCredential)
        ));
        // A key the vault was never asked (an earlier refusal stopped the reads).
        assert!(matches!(
            credential(&template, &BTreeMap::new()),
            Err(send::Error::MissingCredential)
        ));
        assert_eq!(answer(Ok("x".into())).unwrap(), b"xy".to_vec());
    }

    /// F-ROUTE-5: only the page manages routes.
    #[test]
    fn f_route_5_page_only() {
        assert!(is_page("page"));
        for other in ["mod:consumer", "agent:claude", "host", "", "Page", "page "] {
            assert!(!is_page(other), "{other}");
        }
    }

    /// F-ROUTE-1: a route is checked and stored under its host key.
    #[test]
    fn f_route_1_checked_route() {
        let route = |host: &str, header: &str, value: &str| routes::Route {
            host: host.into(),
            header: header.into(),
            value: value.into(),
        };
        assert_eq!(
            checked_route(&route(
                "API.Example.test.",
                "Authorization",
                "Bearer {jev.key}"
            ))
            .unwrap(),
            "api.example.test"
        );
        assert!(matches!(
            checked_route(&route("http://x", "A", "{k}")),
            Err(routes::RouteError::BadHost)
        ));
        assert!(matches!(
            checked_route(&route("x.test", "Host", "{k}")),
            Err(routes::RouteError::BadHeader)
        ));
        assert!(matches!(
            checked_route(&route("x.test", "A", "literal-secret")),
            Err(routes::RouteError::BadValue)
        ));
    }

    /// F-ROUTE-2, F-SECRET-1, F-SECRET-2: one route per host, replaced by the next put; the state
    /// and what the page lists hold the template, never a value.
    #[test]
    fn f_route_2_one_route_per_host() {
        let mut all = Routes::new();
        let route = |host: &str, value: &str| routes::Route {
            host: host.into(),
            header: "Authorization".into(),
            value: value.into(),
        };
        put_route(&mut all, route("api.example.test", "Bearer {jev.key}")).unwrap();
        put_route(&mut all, route("API.example.test.", "Token {jev.key}")).unwrap();
        assert_eq!(all.len(), 1);
        assert_eq!(all["api.example.test"].value, "Token {jev.key}");
        assert!(put_route(&mut all, route("api.example.test", "secret-without-key")).is_err());
        assert_eq!(all["api.example.test"].value, "Token {jev.key}");
        let saved = String::from_utf8(serde_json::to_vec(&all).unwrap()).unwrap();
        assert_eq!(
            saved,
            r#"{"api.example.test":{"header":"Authorization","value":"Token {jev.key}"}}"#
        );
    }

    /// F-ERR-3, TECHNICAL 4 (review S490 F1.2): an upstream trailer error is upstream-failure;
    /// `tests/upstream-failure.json` proves the same through a whole `send`.
    #[test]
    fn f_err_3_trailer_error_is_upstream_failure() {
        assert!(ended(Ok(None)).is_ok());
        for error in [
            ErrorCode::HttpResponseIncomplete,
            ErrorCode::ConnectionTerminated,
            ErrorCode::InternalError(Some("upstream said secret-9d41".into())),
        ] {
            assert!(matches!(
                ended(Err(error)),
                Err(send::Error::UpstreamFailure)
            ));
        }
    }

    /// F-ERR-4: every error is a bare case; none can carry text.
    #[test]
    fn f_err_4_errors_are_cases() {
        for error in [
            send::Error::NotInScope,
            send::Error::MissingCredential,
            send::Error::VaultUnavailable,
            send::Error::BadRequest,
            send::Error::UpstreamFailure,
        ] {
            assert_eq!(std::mem::size_of_val(&error), 1);
        }
    }
}
