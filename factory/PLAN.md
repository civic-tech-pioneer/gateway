# Plan

Kept by the deputy (`/deputy`). The factory's process: `.claude/factory/README.md`.

## In flight

## Sketched

### S496 gateway upkeep: a route's own `Authorization` reaches its host on watane rc.9 (guard, gateway#9 #7; readies the ST7b demo)
Sketched 2026-12-13 by Deputy Scissors. Guard: watane v0.1.5-rc.9 (S491, watane#723 #726) now delivers a mod's own `Authorization`, `Cookie` and `Proxy-*` to its granted hosts on `wasi:http`, so the gateway's pinned rc.8 and `tests/authorization-route.json` (which expects the old refusal) go stale, and the ST7b demo (system-one P26 outcome 5, the human's rc.9 Mac test) needs the gateway on rc.9. Small on purpose: it unblocks the main line's demo. Builder Codex, reviewer Claude. No adversary run: no boundary changes in the gateway (the credential path is unchanged; only the expectation of watane's behaviour).
1. CI and `check.sh` run on watane 0.1.5-rc.9 (`.github/workflows/factory-ci.yml`, spec TECHNICAL's pin line), and `tests/authorization-route.json` expects the route's `Authorization: Bearer <value from the vault>` to be sent upstream, with no credential in any error or the caller's response (gateway#9; the S491 builder saw 49/49 with the updated expectation).
2. The real-host leg (S490 outcome 5) runs on rc.9: a route with `Authorization` reaches a real HTTPS host named only by the caller's scope, and a local address is still refused.
3. Open point O-2 in `spec/FUNCTIONAL.md` is closed (watane rc.9 admits a mod's own credential headers on `wasi:http`, watane host TECHNICAL 19.4), and F-ROUTE-1 and TECHNICAL 3 say "no ASCII control byte" as the code checks (gateway#7).
- Touches: `.github/workflows/factory-ci.yml`, `check.sh` where it pins, `tests/`, `spec/FUNCTIONAL.md` (O-2, F-ROUTE-1), `spec/TECHNICAL.md` (pin line, 3, 4 where it names the rc.8 failure). Interfaces: none changed (`mods:gateway/send@0.1.0` as built).
- Constraints: `Fixes #9`, `Fixes #7`. No change to the route, scope or vault logic. This repository has auto-merge off: the deputy merges by hand.
- spec-check: not run; upkeep whose spec edits close an open point and narrow one word to the code.

## Done

## Deputy decisions

- 2026-12-13 (Deputy Scissors): S490 built on option (a) of Q-S490 (buffered records, `mods:gateway@0.1.0`) while the human's answer is pending.
- 2026-12-13 (Deputy Scissors): the 2026-12-08 hold is met (watane async-first A2 and A3 done); S490 depends on no host stream or durable request beyond 0.2.0 as built.

## Human answers

- 2026-12-13 on Q-S490 (gateway#8): "I'm okay with moving forward with (a) if it is already built." The interface block leaves `design/VISION.md` for TECHNICAL ("a vision shouldn't contain technical details"); the sync session makes that edit.

- 2026-12-08 (the human, relayed by the sync session): **hold: watane async redesign** ("It's async design first, then safety can come after."). Until watane's design document lands, sketch no slice that adds to or depends on watane host streams (host TECHNICAL 19.2), the call limits (6.2, 6.3), host durable requests (19.6) or system-one's start/poll/expiry. The streaming part of watane#480 waits on the design; its vault and scope parts do not.
## Waiting on the human


## Friction

- 2026-12-13: auto-merge is off on this repository, so every plan PR and slice merges by hand.

## Suite time
