# Gateway: technical specification

How the gateway realises [`FUNCTIONAL.md`](FUNCTIONAL.md), on watane's host surface (`spec/` of the
watane checkout: pkg 4.2, 4.5, 4.7; host 6.8, 6.15, 19.4; dev 8.1). Code cites the sections here as
`(TECHNICAL n)`.

## 1. Constraints

Realises: – (watane's mod model and the vision's Never list)

- A watane mod: a Rust logic part built to `wasm32-wasip3`, a page in `ui/`, a WIT world between
  them; `watane-dev` checks, builds and tests it. Each call runs in a fresh instance (host 6.5), so
  nothing survives a call except the mod's private state.
- Crates: `wit-bindgen` (with `async-spawn`) and `serde_json`, as watane's template allows, and
  `serde` (derive), which watane's allowlist has. No other dependency: the URL and header rules are
  the gateway's own code (section 3).
- The host surface is `watane:host@0.2.0` only, with `wasi:http@0.3.0`. CI pins watane
  `0.1.5-rc.9`, which carries the any-HTTPS-host grant (S481, collective-stack C14) and admits a
  mod's own credential headers to its granted hosts on `wasi:http` (watane S491).
- Grants, from the world and `mod.toml` (watane pkg 4.2, 4.5): private storage; `caller` (no
  grant); a call to `mods:vault/read` with the request scope `*`; `[http] any_host = true` and no
  named host (`http-any`). No environment, no `manage` of the host.

## 2. Parts and the interface

Realises: F-SEND-*, F-ROUTE-5, F-FAKE-*

| Part | Folder | Reason to exist | Depends on |
|---|---|---|---|
| the gateway | `.` (`mod.toml`, `deps.json`, `wit/`, `logic/`, `ui/`, `tests/*.json`) | sends for its callers with the route's credential | watane host, the vault's `read` |
| the scripted fake | `fake/` | answers `send` from scripted responses, for previews and consumers' tests | watane host |
| the shared rules | `logic/src/rules.rs`, a byte-identical copy in `fake/logic/src/rules.rs` | one URL reading, scope rule, request check and response filter for both mods | none |
| the page | `ui/` | the participant's routes | the gateway's `routes` |

Both mods are package `mods:gateway@0.1.0` and share `wit/send.wit` and `tests/send.json` byte
for byte; `./check.sh` compares the copies. The gateway adds `wit/routes.wit`; the fake adds
`fake/wit/script.wit`.

The public interface (collective-stack C12, as amended by the deputy's answer to BLOCKED S490),
`wit/send.wit`:

```wit
package mods:gateway@0.1.0;

interface send {
  enum error { not-in-scope, missing-credential, vault-unavailable, bad-request, upstream-failure }
  record header { name: string, value: list<u8> }
  record request { method: string, url: string, headers: list<header>, body: list<u8> }
  record response { status: u16, headers: list<header>, body: list<u8> }
  send: async func(request: request) -> result<response, error>;
}
```

A consumer imports `mods:gateway/send@0.1.0`, copies `wit/send.wit` to
`wit/deps/gateway/send.wit` beside the gateway's world, puts `"mods:gateway": null` in its
`deps.json`, and states its hosts in `mod.toml` as
`[request_scopes] "mods:gateway/send" = "api.jev.ai"`.

Why records and not `wasi:http` types (FUNCTIONAL O-1): watane pkg 4.7 lets a host resource cross
a mod link only as a provider's `result<session, E>`, and a future or stream never in a nested-call
parameter nor wrapped in a result; `watane-dev check` refuses the `wasi:http` form with `[export]
send.send: a mod-defined resource never crosses a link` (spike 1 of S490). It accepts only the
namespace `mods` for a mod's package (pkg 4.7, rule `wit`), so not `secrets:gateway`. The gateway
itself still sends with `wasi:http@0.3`.

The managing interface, `wit/routes.wit` (the gateway's page only; never public):

```wit
interface routes {
  record route { host: string, header: string, value: string }
  enum route-error { bad-host, bad-header, bad-value, not-page }
  %list: async func() -> result<list<route>, route-error>;
  put: async func(route: route) -> result<_, route-error>;
  remove: async func(host: string) -> result<bool, route-error>;
}
```

`list` is sorted by host; `put` stores the host as section 3 reads it; `remove` answers whether a
route was there.

The fake's `fake/wit/script.wit`:

```wit
interface script {
  use send.{response, error};
  variant answer { respond(response), fail(error) }
  enum script-error { bad-host, not-allowed }
  put: async func(host: string, answer: answer) -> result<string, script-error>;
  remove: async func(host: string) -> result<string, script-error>;
  hosts: async func() -> result<list<string>, script-error>;
}
```

Each `ok` is a short confirmation (`set <host>`, `removed <host>`, `not set <host>`). Only a page
or an agent may call it (`caller.who` is `page` or starts with `agent:`); watane's contract harness
runs its steps as the page (watane dev 8.1).

## 3. Formats

Realises: F-SCOPE-1, F-REQ-1, F-REQ-2, F-REQ-3, F-ROUTE-1, F-SEND-4

All in `rules.rs` (shared) unless named.

- **URL**: `https://` (scheme in any case), then the authority up to the first `/`, `?` or `#`,
  then the path and query; a fragment is dropped; an empty path is `/`. The authority holds no
  `@` (no user name or password) and no `[` (an IPv6 literal is not read). A `:<port>` is 1 to 5
  digits, 1 to 65535. The path and query hold no space and no control character. Anything else is
  bad-request.
- **Host** (as watane host 19.4 reads it): lower case, one trailing dot dropped; labels of
  `a`-`z`, `0`-`9` and `-`, 1 to 63 bytes, not starting or ending with `-`, at most 253 bytes in
  all. A host whose last label starts with a digit must be an IPv4 address in dotted decimal
  (four numbers 0 to 255, no leading zero): the gateway never reads a name that watane's URL
  parser would read as another address. Its **key** is the host, with `:<port>` when the port is
  given and is not 443. The request leaves with that key as its authority, so the host checked is
  the host dialled.
- **Scope**: split on space, tab, LF, CR and `,`; empty pieces dropped; each piece read as a host
  key (lower case, trailing dot dropped, port 443 dropped); a piece that is not one covers
  nothing. No scope covers nothing.
- **Method**: an HTTP token (RFC 9110 `tchar`); `GET`, `HEAD`, `POST`, `PUT`, `DELETE`,
  `CONNECT`, `OPTIONS`, `TRACE` and `PATCH` as written map to their `wasi:http` cases, any other
  token to `other`.
- **Header**: a name that is an HTTP token; a value with no byte below 0x20 but tab, and no 0x7f.
  A **credential header** is `authorization`, `cookie`, a name starting with `proxy-`, or the
  route's header name of the request's host, compared without case.
- **Body**: at most 1,048,576 bytes, each way.
- **Value template**: 1 to 4096 bytes, no ASCII control byte; literal text and `{<key>}` parts,
  where `<key>` has the vault's key form (`[a-z0-9]+(\.[a-z0-9]+)*`, at most 128 bytes); any other
  `{` or `}` is bad-value; at least one key. The filled value is the template with each part
  replaced by the key's vault value; a filled value that fails the header-value rule above is
  missing-credential.
- **Route header name**: an HTTP token, not `host` and not starting with `proxy-`.
- **Response headers**: every upstream header but `set-cookie` (without case), in upstream order.
- **State** of the gateway (`watane:host/state`): `routes`, a JSON object, host key to
  `{"header": <name>, "value": <template>}`. A missing or unreadable document reads as empty.
- **State** of the fake: `script`, a JSON object, host key to `{"respond": <response>}` or
  `{"fail": <error case>}`.

## 4. Behaviour

Realises: F-SEND-*, F-SCOPE-2, F-SCOPE-3, F-SCOPE-4, F-REQ-*, F-ERR-*, F-ROUTE-2, F-ROUTE-3, F-ROUTE-4, F-ROUTE-5, F-SECRET-*, F-PAGE-*, F-FAKE-1

**`send.send(request)`** (gateway), in this order; the first that fails answers:
1. Read the URL (section 3): bad-request.
2. Read `caller.request-scope` for this call; a scope that does not cover the host key:
   not-in-scope. A page or an agent has no scope (watane host 6.15).
3. Check the method, each header and the body size (section 3); a credential header, by the
   route of this host as the state holds it now: bad-request.
4. Build the `wasi:http` fields from the caller's headers; a header watane refuses
   (`header-error`): bad-request.
5. Read the route of the host from state. With a route: read each key of its template from the
   vault (`mods:vault/read.get`, the gateway's scope `*`), in template order. `not-found` or
   `bad-key`: missing-credential; `not-in-scope`: vault-unavailable. Fill the template; a value
   that is not a valid header value (section 3): missing-credential. Append the route's header
   with the filled value; watane refusing that header: upstream-failure. No route: no header
   is added.
6. Send with `wasi:http/client.send`: scheme `https`, the host key as authority, the path and
   query as read, the caller's method and body. Any error, a 3xx response among them (watane
   refuses redirects, host 19.4): upstream-failure.
7. Forward the response: the status, its headers without `set-cookie`, and its body read to its
   end, at most 1 MiB. A body over that, or a failed read or trailer: upstream-failure.

Steps 6 and 7 are two functions, `forward` (answers the head and the body's stream) and `buffer`
(reads that stream to its end), so a later streamed `send` reuses `forward` unchanged
(section 7).

A credential exists only inside step 5 and the outgoing request. No error carries text, the
gateway writes no log, and no `expect` message names a value. A vault that is not linked, or a
withdrawn call grant, fails the whole call in watane, before an answer: the gateway cannot turn
it into vault-unavailable.

**`routes`**: every function first checks `caller.who` is `page`, else not-page, before any read
or write. `put` checks the host (bad-host), the header name (bad-header) and the template
(bad-value), then writes `routes` with the host key. `remove` of a malformed host is bad-host.

**The page** (`ui/`): a form (host, header, value template) calls `routes.put` and clears the
fields once it succeeds; a refusal keeps them and says why in the page's own words. A table from
`routes.list` with replace (fills the form) and remove. The page shows only its own text for each
`route-error` case and one generic text for anything else, never an error's own words. It re-reads
on `changed`. A template names keys; the page never sees a credential.

**The fake**: steps 1 to 3 as the gateway (without a route, so only `authorization`, `cookie` and
`proxy-*` are credential headers), then the scripted answer of the host: `respond` answers that
response with `set-cookie` dropped, `fail` answers that error; a host with no script:
upstream-failure. No vault, no network, no log.

## 5. Tests

Realises: F-FAKE-2

| Level | Where | What it proves |
|---|---|---|
| unit (Wasm) | `logic/src/*.rs`, `fake/logic/src/*.rs` | URL and host reading, scope rule, request checks, template parse and fill, header filter, the order of `send`'s checks, the error mapping |
| contract | `tests/send.json` = `fake/tests/send.json` (byte-identical), `tests/forward.json`, `tests/missing-credential.json`, `tests/bad-credential.json`, `tests/vault-unavailable.json`, `tests/upstream-failure.json`, `tests/redirect.json`, `tests/authorization-route.json`, `tests/route-header-refused.json`, `tests/routes.json`, `fake/tests/script.json` | `send`'s refusals as a scoped caller on both mods; forwarding with a faked vault and a faked `wasi:http` send, and each error after step 4; a redirect refused; a mod's own `Authorization` header accepted by watane, `set-cookie` dropped and no credential in the caller's response; the route's header appended (a `Connection` route, which watane refuses: upstream-failure); the page-only routes; the fake's script |
| page | `tests/page.test.js` (node, a scripted `watane` and a small DOM) | the form, the table, and only known error texts on the page |
| gate | `tests/gate.test.sh` | the gate's shared-copy checks fail on a drifted copy |

A contract step may run as a named caller with a scope (watane dev 8.1, `caller` and `scope`), so
the scope rule is proven in the contract files. The `wasi:http/client` fake answers one response
for every send of a file and does not show the request sent, so the credential header itself is
proven by unit tests of the request the gateway builds. A real HTTPS host (FUNCTIONAL F-HOST-1)
needs a person's grant of `http-any` in an installed watane; a preview never takes the real
transport (watane host 6.8). Accepted risk R1.1: the real-host leg on watane rc.9, "a local
address is refused" (watane host 6.8) included, is shown on the human's rc.9 Mac test (ST7b
demo), not in the cloud (the proxy refuses echo hosts, there is no vault repository, the Linux
archive holds no app); if that test fails, it comes back as a slice. `./check.sh` is the gate:
docs, spec-lint, the copies, `cargo fmt` and `clippy` of each crate, `watane-dev` at the version
CI pins, `watane-dev test` of each mod with its grants, then `tests/page.test.js`.

## 6. Security

Realises: F-SCOPE-*, F-REQ-*, F-ERR-4, F-ROUTE-5, F-SECRET-*, F-HOST-1

Assets: the credentials the routes fill from the vault; the authority the any-host grant gives.

| Boundary | Attacker | Holds by | Files |
|---|---|---|---|
| Scope check | a granted mod sending to a host its approved scope does not name, or a page or agent sending at all | each `send` decides from `caller.request-scope` of that call; the URL read strictly, so the host checked is the authority sent | `logic/src/lib.rs`, `logic/src/rules.rs`, `fake/logic/src/lib.rs`, `fake/logic/src/rules.rs`, `wit/send.wit`, `mod.toml` |
| No credential to the caller | a granted mod trying to read or spoof the credential | the caller's own credential headers refused; errors are bare cases; no log; the credential only in the outgoing request | `logic/src/lib.rs`, `logic/src/rules.rs` |
| Routes are the page's | a mod granted a call to `routes`, or an agent through the gateway's tools | every `routes` function checks `caller.who` is `page` first; templates name keys, never values | `logic/src/lib.rs`, `wit/routes.wit`, `ui/` |
| The fake reaches nothing real | a consumer's preview | the fake has no vault call, no HTTP import and no grant but storage | `fake/` |

Not protected: a caller whose scope names a routed host sends any request there with the
credential (that is what the participant approved); an upstream that echoes request headers in
its response hands the credential to the caller. The gateway holds `http-any` and a vault scope
`*`: the participant trusts the gateway itself (watane `F-VAULT-4`). watane, not the gateway,
refuses a local address on the any-host path (host 6.8). A route's literal text is not a secret
and is shown on the page; a participant who types a secret there instead of a key shows it.

## 7. Decisions

Realises: – (the choices below, with their reasons)

| Rule in force | Reason | Cost to undo |
|---|---|---|
| package `mods:gateway@0.1.0`, interface `send` | watane allows only `mods` | high: every consumer's import; the scope key stays |
| records with buffered bodies, not `wasi:http` types (deputy, BLOCKED S490 option (a)) | no resource or wrapped stream crosses a mod link (pkg 4.7); host bodies are bounded to 1 MiB anyway | low to widen: a streamed `send` is an additive function in a new minor version, reusing `forward` |
| a host with no route is sent without a credential | the vision, "Routes" | low |
| a caller setting the route's own header is bad-request | it could otherwise spoof or shadow the credential | low |
| no IPv6 literal, no name ending in a numeric label but a dotted quad | the host checked must be the host watane dials | low |
| no log | nothing in the outcomes needs one; none can leak | low |
| the fake shares `rules.rs`, `send.wit` and `send.json` byte for byte | consumers see the same refusals on the fake as on the gateway | low |

## 8. Not designed yet

- A streamed response body (FUNCTIONAL, Later).
- Accepted risk (S490 r1): the page shows no generic error if `watane.call` throws synchronously instead of rejecting; that takes a failed bridge.

## 9. Open

- O-1 The interface's form: FUNCTIONAL O-1.
