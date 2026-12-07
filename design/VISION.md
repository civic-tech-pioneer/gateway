# Gateway: vision

Why this mod exists, what it owns and the order of work. With `FUNCTIONAL.md` (what) and
`TECHNICAL.md` (how) it is this mod's spec chain, in that order of truth. Status: incubating
(draft of 2026-12-07; no repository yet). Paths such as `spec/…` are watane's.

## Why

A mod that needs an identity to reach a service should not hold the key. The human,
2026-12-02: "Make the host an unprotected gateway that mods are granted access to when their
user wants them to allow network access without any identity/credentials. Then the gateway
becomes a mod that facilitates identity/credential injection into network requests that it
reads from the vault, through configuration (e.g. host/path => header name + vault key, etc.).
The secure gateway mod is then what other mods use to obtain network access that includes
identification."

So the gateway sends HTTPS requests for the mods that call it, adds the credential from the
vault (`../vault`), and streams the answer back. The calling mod never reads the key (F-VAULT-2).

## Who

- **Makers of mods** that call an API with the participant's key: the Jev mod of system-one
  first, which then needs no host account.
- **The participant**, who configures which header goes to which host, and who sees at each
  consumer's install which hosts it asks the gateway to reach.

## Decisions (co-design with the human, 2026-12-07)

- **Destinations.** The human: "A gateway can reach any destination in principle. Downstream
  dependent mods request grants for specific hosts with their release." The human chose that
  **the gateway checks everything**: it holds a host grant to any HTTPS host (a new watane grant,
  not the `[http] hosts` list of at most 16), and checks each request against its caller's
  approved scope. The host-checked alternative, where the gateway borrows its caller's own
  `[http]` grants, was not chosen.
- **The consumer's scope.** The human: "Just host is granular enough. No need for paths/methods
  at this point." A consumer's request scope for the gateway (F-VAULT-4) lists hosts, one per
  line (`api.jev.ai`), shown at install with the call grant. A request passes when its URL host,
  read as host 6.8 reads it, is one of them. A caller with no approved scope sends nothing.
- **Routes** (chosen as recommended). One route per host: a header name and a value template
  that names vault keys, edited on the gateway page:

  ```text
  api.jev.ai      Authorization: Bearer {jev.key}
  api.github.com  Authorization: token {github.token}
  api.example.com X-Api-Key: {example.key}
  ```

  A host with no route is sent without credentials. A consumer's own `Authorization`, `Cookie`
  and `Proxy-*` headers are refused, so it cannot spoof or read one. Query-string keys, request
  signing (AWS) and OAuth refresh are later route kinds or other gateways (PROPOSAL item 7:
  providers are picked).
- **The gateway's own vault scope** is `*`: its routes decide the keys, so its install says
  "all keys".
- **The interface and streaming** (chosen as sketched). The gateway starts its own
  `https-stream` with the credential header, opens a mod stream to its caller, and forwards every
  item in `https-stream`'s exact forms (host 19.4), deferring and resuming when the caller is full
  (host 19.2, Forwarding). This works on today's host. It drops `set-cookie` from the response
  headers and passes the rest unchanged:

  ```wit
  package secrets:gateway@0.1.0;

  interface send {
    enum error {
      not-in-scope,        // host not in the caller's approved scope
      missing-credential,  // the route names a key the vault lacks
      vault-unavailable,
      bad-request,         // not https, or a credential header set
    }
    /// request: the JSON of https-stream.start, without account.
    /// Returns the id of a stream to the caller (stream-sink): first
    /// {status, headers}, then SSE events or 64 KiB chunks, then
    /// ended(outcome) as https-stream ends.
    start: func(request: string) -> result<string, error>;
  }
  ```

  A consumer must export `stream-sink`. The hand-off of the host stream was not chosen: it would
  need a host change, and the gateway could then strip nothing.

## Owns

- Credentialed HTTPS for other mods: routes from host to header, the scope check per caller,
  and the forwarded stream.
- The public `secrets:gateway` interface, its contract tests, and a scripted fake that consumers'
  previews use. A preview never reaches a real vault or a real host.

## Never

- Never a credential in an item, an error, a log or a page.
- Never a request to a host that the caller's approved scope does not name.
- Never a store of secrets: values come from a vault at each use.
- Never one vendor's protocol: the request is the `https-stream` request.

## Provides and consumes

- Provides `secrets:gateway` `send` (collective-stack contract C12, proposed).
- Consumes `secrets:vault` `read` (C11) with scope `*`; from watane: `https-stream` with
  credential headers to granted hosts (spec TECHNICAL 9), the new any-HTTPS-host grant, the
  request scope a provider reads for its caller (F-VAULT-4), streams, `caller`, a page.

## Order of work

0. watane's host surface first, then the vault.
1. **The contract and the mod.** `secrets:gateway` with its contract tests and scripted fake;
   the mod with routes, the scope check, forwarding and the page.
2. **The Jev mod on the gateway** (system-one): it sends to `api.jev.ai` through the gateway with
   the scope `api.jev.ai`. system-one's charter line "never a key in a mod: the host keeps it"
   becomes "never a key in this mod: the gateway adds it".
3. watane then retires the account `judge` and the mark `judge = true` (PROPOSAL item 8). The
   account `openai` stays.
