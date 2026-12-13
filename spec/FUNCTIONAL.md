# Gateway: functional specification

What the gateway does, seen from a mod that sends through it, from the participant, and from a
maker who builds such a mod. Below [`VISION.md`](../design/VISION.md), above
[`TECHNICAL.md`](TECHNICAL.md). Requirement ids are `F-<AREA>-<n>`; tests cite them. watane's own
requirements are cited as `watane F-VAULT-4` and are watane's to keep; the vault's as
`vault F-READ-1`. Statements of what the gateway does are decided requirements; "may" and "can"
about a person or a mod describe what the gateway allows or enables.

## Terms

| Term | Meaning |
|---|---|
| caller | a mod that calls the gateway's `send`, named by its identity (`local/<slug>` or `<publisher>/<slug>`) |
| request | what a caller asks the gateway to send: a method, an HTTPS URL, headers and a body of at most 1 MiB |
| response | what the gateway answers: the upstream status, its headers without `set-cookie`, and its whole body |
| host | the host of a request's URL, read as watane reads it (host 6.8): lower case, one trailing dot dropped, `:<port>` kept unless it is 443 |
| scope | the text a caller stated for the gateway's `send` and the participant approved with the call grant (`watane F-VAULT-4`); the gateway reads it as a list of hosts |
| covers | a scope covers a host when one of its entries equals the host |
| route | the participant's rule for one host: a header name and a value template |
| value template | the text of a route's header value; it names vault keys in braces (`Bearer {jev.key}`) and holds no secret itself |
| credential | the header value a route gives once its keys are filled from the vault |
| credential header | `Authorization`, `Cookie`, any `Proxy-*` header, and the header the route of the request's host names |
| upstream | the HTTPS host a request goes to |
| scripted fake | a second mod of the same interface, "Gateway (scripted)", that answers from responses a maker scripts, for previews and contract tests of consumers |
| not-in-scope, missing-credential, vault-unavailable, bad-request, upstream-failure | the five errors of `send` (collective-stack C12) |

## Requirements

### 2.1 Sending (serves the vision's Why: "sends HTTPS requests for the mods that call it, adds the credential"; Owns: "the forwarded stream")

- **F-SEND-1** When a caller sends a request to a host its scope covers, the gateway sends it to that host over HTTPS, with the caller's method, path, query, headers and body, and answers with the upstream response.
- **F-SEND-2** When the request's host has a route, the gateway adds the route's header with the credential, filled from the vault at that call; the caller never receives the credential from the gateway.
- **F-SEND-3** When the request's host has no route, the gateway sends the request without a credential.
- **F-SEND-4** The response holds the upstream status, every upstream header except `set-cookie` (any case), and the upstream body read to its end.
- **F-SEND-5** The gateway follows no redirect: watane refuses a 3xx response (host 19.4), so the gateway answers upstream-failure and the caller gets no `Location`.

### 2.2 The caller's scope (serves the vision's Decisions: "The consumer's scope"; Never: "a request to a host that the caller's approved scope does not name")

- **F-SCOPE-1** The gateway reads a scope as hosts separated by spaces, tabs, line ends or commas. An entry that is not a host covers nothing.
- **F-SCOPE-2** If the caller's scope does not cover the request's host, the gateway answers not-in-scope and sends nothing.
- **F-SCOPE-3** A caller with no approved scope, and any call from a page or an agent, gets not-in-scope for every request.
- **F-SCOPE-4** The gateway decides each request from the scope that watane gives it for that call; a changed or withdrawn approval applies at the next call.

### 2.3 Refused requests (serves the vision's Decisions: "Routes": "A consumer's own `Authorization`, `Cookie` and `Proxy-*` headers are refused")

- **F-REQ-1** If a request's URL is not `https`, holds a user name or password, has no host, or names its host in a form the gateway does not read (TECHNICAL 3), the gateway answers bad-request and sends nothing.
- **F-REQ-2** If a request sets a credential header itself, in any case, the gateway answers bad-request and sends nothing.
- **F-REQ-3** If a request's method or a header name is not an HTTP token, a header value holds a control character, its body is over 1 MiB, or watane refuses one of its headers, the gateway answers bad-request and sends nothing.
- **F-REQ-4** A malformed URL is answered bad-request before the scope is read; a well-formed request outside the caller's scope is answered not-in-scope before its headers are checked.

### 2.4 Errors (serves C12 and the vision's Never: "a credential in an item, an error, a log or a page")

- **F-ERR-1** If a route names a key that the vault has no value for, or a value that cannot be a header value, the gateway answers missing-credential and sends nothing.
- **F-ERR-2** If the vault refuses the gateway's own read (its scope was withheld), the gateway answers vault-unavailable and sends nothing.
- **F-ERR-3** If the upstream cannot be reached, watane refuses the send or its 3xx response, the response is over 1 MiB, or its body fails before its end, the gateway answers upstream-failure.
- **F-ERR-4** Each error is one of the five cases and carries no text, so no error holds a credential.

### 2.5 Routes (serves the vision's Decisions: "Routes"; "The gateway's own vault scope")

- **F-ROUTE-1** A route has a host, a header name that is an HTTP token and not `Host` or a `Proxy-*` header, and a value template of 1 to 4096 bytes with no control character, that names at least one vault key in braces. The gateway refuses any other route: bad-host, bad-header or bad-value.
- **F-ROUTE-2** There is at most one route per host; putting a route for a host replaces its route.
- **F-ROUTE-3** A change of routes applies at the next call.
- **F-ROUTE-4** The gateway reads each key of a route from the vault at each use, under its own scope `*`; it keeps no credential between calls.
- **F-ROUTE-5** If anything but the gateway's own page calls a routes function, the gateway refuses it with not-page and changes nothing.

### 2.6 No credential shown (serves the vision's Never: "a credential in an item, an error, a log or a page"; "a store of secrets")

- **F-SECRET-1** No function of the gateway returns a credential: `send` answers the upstream response, and the routes functions answer value templates, which name keys only.
- **F-SECRET-2** The gateway writes no log and keeps no credential in its state.

### 2.7 The page (serves the vision's Who: "The participant, who configures which header goes to which host")

- **F-PAGE-1** The gateway's page lists the routes, one per host, with the header name and the value template.
- **F-PAGE-2** The page lets the participant add, replace and remove a route, and says why a route is refused in its own words.
- **F-PAGE-3** The page shows only its own texts for a failed call, never the error's own words.

### 2.8 For makers (serves the vision's Owns: "the public interface, its contract tests, and a scripted fake")

- **F-FAKE-1** The gateway project provides a scripted fake of `send`. A maker, through an agent or a contract test, scripts per host a response or one of the five errors; the fake applies the gateway's scope rule and request checks, drops `set-cookie`, and never reaches a vault or the network.
- **F-FAKE-2** The gateway's contract tests of `send` pass against the gateway and against the scripted fake.

### 2.9 The real host (serves the vision's Decisions: "Destinations")

- **F-HOST-1** The gateway asks watane for the any-HTTPS-host grant and no named host; a request reaches a host only when the caller's scope names it, and watane refuses a local address.

## Quality

- Refusals name their cause: the five errors of `send`; bad-host, bad-header, bad-value and not-page on the routes functions.
- Visible limits: request and response bodies of at most 1 MiB each (watane host 19.4); a value template of at most 4096 bytes.

## Journeys

### J1: Alice's judge reaches a service through her gateway

Alice keeps `example.key` in her vault. On the gateway page she adds the route `api.example.test`
`X-Api-Key: {example.key}` (F-ROUTE-1, F-PAGE-1). She installs a mod whose scope for the gateway
is `api.example.test`. It sends `GET https://api.example.test/v1/ping`; the gateway adds
`X-Api-Key` from the vault and answers the upstream response without its `set-cookie`
(F-SEND-1, F-SEND-2, F-SEND-4). The mod asks for `https://other.example/`: not-in-scope
(F-SCOPE-2). It sets its own `Authorization`: bad-request (F-REQ-2). Alice deletes `example.key`
from the vault: missing-credential (F-ERR-1). She changes the route on the page and the next call
uses it (F-ROUTE-3).

### J2: A maker builds on the gateway

Dave's mod sends through the gateway. His contract tests fake `mods:gateway/send`; his preview
uses the scripted fake, where his agent scripts a response for `api.example.test` and an error
for another host. His mod's scope decides what it gets, with the gateway's own errors (F-FAKE-1,
F-FAKE-2).

## Later

- A streamed response body: an additive function in a new minor version (TECHNICAL 7).
- Route kinds beyond one header per host: query-string keys, request signing, OAuth refresh (the
  vision, "Routes").

## Open

- O-1 The vision's interface block names package `secrets:gateway@0.1.0` with `wasi:http`
  request and response types and a body "copied as it arrives". watane pkg 4.7 lets no resource,
  and no future or stream in a parameter or wrapped in a result, cross a mod link, and accepts only
  the namespace `mods`; so `send` is built as `mods:gateway/send@0.1.0` with records and buffered
  bodies (the deputy's answer to BLOCKED S490, option (a)). The vision's block awaits the human's
  approval. Owner: the deputy, with the human.
- O-2 watane rc.8 refuses `Authorization`, `Cookie` and `Proxy-*` on every `wasi:http` request,
  the gateway's included (host 19.4), although watane's spec lets a mod set its own credential
  headers to its granted hosts (watane TECHNICAL 9, "Vault and gateway"; it names `https-stream`).
  Until watane admits them on `wasi:http` for a mod with the any-host grant, a route whose header
  is `Authorization` fails at send with upstream-failure (TECHNICAL 4). Owner: the watane deputy
  (C14).
