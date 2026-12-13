# Plan

Kept by the deputy (`/deputy`). The factory's process: `.claude/factory/README.md`.

## In flight

## Sketched

### Initiative part: collective-stack / P25 (the gateway mod, ST7b)
Ledger: https://github.com/civic-tech-pioneer/watane-mods/blob/main/initiatives/collective-stack.md (commit 005a37e). Copied 2026-12-13 by Deputy Scissors. Story ST7b: Alice's judge reaches Jev through her gateway; the Jev mod never reads `jev.key`. Builds on P23 (vault), P24a and P24b (watane, both in v0.1.5-rc.8). Line, verbatim:
| ST7b | gateway | P25: the gateway mod on `watane:host@0.2.0`: `secrets:gateway` `send` (C12) with its contract tests and a scripted fake; one route per host (a header and a value naming vault keys) edited on its own page; at each use the credential fetched from the vault (C11, scope `*`) and added; the scope check per caller (C14 request scope); the response forwarded; a consumer's own `Authorization`, `Cookie`, `Proxy-*` refused and `set-cookie` dropped; never a credential in an item, error, log or page. Its real-host leg needs P24b | owns "credentialed HTTPS for other mods: routes from host to header, the scope check per caller, and the forwarded stream"; "the public `secrets:gateway` interface, its contract tests, and a scripted fake" | P23, P24a; real-host leg P24b | no | agreed 2026-12-12: waits on P24a (its real-host leg on P24b) | |
Contracts, verbatim:
| C11 | vault | the gateway (ST7b), any mod; in ST7a the vault's fixture consumer | `secrets:vault@0.1.0` `read`: `get(key)` returns the value of a key in the caller's approved scope; `keys()` lists existing keys the caller's scope covers; errors not-found, not-in-scope, bad-key; no value ever in an error | vault-owned contract tests and a scripted fake | agreed 2026-12-08 (vault ACCEPT) |
| C12 | gateway | system-one (P26) | `secrets:gateway` `send` on `watane:host@0.2.0`: one awaited call taking a `wasi:http` request to a host the caller's approved request scope names; the gateway adds the route's credential from the vault at each use and forwards the response; errors not-in-scope, missing-credential, vault-unavailable, bad-request, upstream-failure; a consumer's own `Authorization`, `Cookie`, `Proxy-*` refused, `set-cookie` dropped; no credential ever in an error. The scope line at install names hosts, one per line (`api.jev.ai`) | gateway-owned contract tests and a scripted fake; system-one's mapping of each error to a C8 refusal tested against the fake | agreed 2026-12-12 (gateway ACCEPT with WIDEN upstream-failure, system-one ACCEPT) |
| C14 | watane | gateway (P25) | Need-level, the watane deputy designs it: D-g1 (pending the human), D-g2 (as built), D-v4, D-s1 | watane-owned: the any-host grant reaches a granted mod's hosts only after the person granted it and never a local address; a preview's scope fixture never reaches a real home | proposed 2026-12-12 (watane ACCEPT; D-g1 waits on the human) |

### S490 gateway: credentialed HTTPS for other mods (collective-stack P25, C12)
Sketched 2026-12-13 by Deputy Scissors. Main line, the gateway's first slice: ST7b (system-one P26 waits on it). Builder Claude (the gateway has no `codex_env`), reviewer Codex if its environment holds this repository, else Claude (say so on the PR). The adversary runs: it holds credentials for other mods.
1. A mod granted `secrets:gateway` `send` with a request scope naming `api.example.test` sends a `wasi:http` request through the gateway and gets the upstream response forwarded, with the route's header added from the vault's key at that call (C11 `read`, scope `*`); the caller never sees the value.
2. Every C12 error comes back as its own variant: not-in-scope (a host its approved request scope does not name), missing-credential (no route, or the vault has no key), vault-unavailable, bad-request (it set its own `Authorization`, `Cookie` or `Proxy-*`), upstream-failure; a response's `set-cookie` is dropped; no credential appears in any error, item, log line or page.
3. The person edits the routes (one per host: a header and a value naming vault keys) on the gateway's own page; a change applies at the next call.
4. The gateway ships `secrets:gateway` with its contract tests and a scripted fake that a consumer (system-one P26) can test against; the fake passes the same contract tests.
5. The real-host leg: on watane v0.1.5-rc.8 with the any-HTTPS-host grant (P24b, C14), a call reaches a real HTTPS host named only by the caller's scope, and a local address is refused.
- First task: the gateway's `spec/FUNCTIONAL.md` and `spec/TECHNICAL.md` from `design/VISION.md` and C12 (with requirement ids the outcomes then cite), the security boundaries under TECHNICAL 6, and `config.toml`'s spec list pointed at the real vision path.
- Touches: the whole repository (new mod: `mod.toml`, WIT `secrets:gateway`, source, page, tests, specs). Interfaces created: `secrets:gateway` `send` (C12, public). Consumed: `secrets:vault@0.1.0` `read` (C11, its scripted fake in tests), watane `watane:host@0.2.0` request scope and the any-host grant (C14).
- Constraints: the interface exactly as C12 says (a change goes back through the ledger); built on 0.2.0 only; tests on the vault's fake, the real-host leg on rc.8. The 2026-12-08 hold (async design first) is met: watane's async design landed (A2, 2026-12-09) and its host core (A3, 2026-12-10).
- spec-check: not run; the gateway has only its VISION (the first task writes the rest).

## Done

## Deputy decisions

- 2026-12-13 (Deputy Scissors): the 2026-12-08 hold is met (watane async-first A2 and A3 done); S490 depends on no host stream or durable request beyond 0.2.0 as built.

## Human answers

- 2026-12-08 (the human, relayed by the sync session): **hold: watane async redesign** ("It's async design first, then safety can come after."). Until watane's design document lands, sketch no slice that adds to or depends on watane host streams (host TECHNICAL 19.2), the call limits (6.2, 6.3), host durable requests (19.6) or system-one's start/poll/expiry. The streaming part of watane#480 waits on the design; its vault and scope parts do not.
## Waiting on the human

## Friction

## Suite time
