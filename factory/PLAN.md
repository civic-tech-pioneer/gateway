# Plan

Kept by the deputy (`/deputy`). The factory's process: `.claude/factory/README.md`.

## In flight

## Sketched

### S515 gateway upkeep: the route header append is pinned again; S496 polish (#12)
Upkeep lane. Issue: #12 (P1.1 first: a test guard lost on rc.9; then P1.2 to P1.5 polish and the R1.1 line). Exempt from the size rule (upkeep). Sketched without own spec-check.
1. A contract test fails if `send` stops appending the route's header (the mutant `outgoing(&request.headers, None)` is caught on the pinned watane), as #12 P1.1 describes; no `expect` key in the http fake.
2. Each other item of #12 holds as its issue states it (P1.2 to P1.5, and R1.1's line in TECHNICAL 5), or the PR says which it leaves and why (`Refs #12`).
- Touches: this repository only (`tests/`, `check.sh`, `logic/src/`, `fake/`, `design/TECHNICAL.md`, `factory/tasks/`). Interfaces: none changed.
- Protects: guard (#12 P1.1), polish (#12).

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
