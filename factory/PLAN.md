# Plan

Kept by the deputy (`/deputy`). The factory's process: `.claude/factory/README.md`.

## In flight

## Sketched

## Done

## Deputy decisions

- 2026-12-13 (Deputy Scissors): S490 built on option (a) of Q-S490 (buffered records, `mods:gateway@0.1.0`) while the human's answer is pending.
- 2026-12-13 (Deputy Scissors): the 2026-12-08 hold is met (watane async-first A2 and A3 done); S490 depends on no host stream or durable request beyond 0.2.0 as built.

## Human answers

- 2026-12-08 (the human, relayed by the sync session): **hold: watane async redesign** ("It's async design first, then safety can come after."). Until watane's design document lands, sketch no slice that adds to or depends on watane host streams (host TECHNICAL 19.2), the call limits (6.2, 6.3), host durable requests (19.6) or system-one's start/poll/expiry. The streaming part of watane#480 waits on the design; its vault and scope parts do not.
## Waiting on the human

- Q-S490 (Door H, asked 2026-12-13 07:35Z): `design/VISION.md:53-75` send interface: (a) buffered records, `mods:gateway@0.1.0` [recommended, built in S490] / (b) records + a streamed response body / (c) a watane design that admits `wasi:http` across mod links. On answer: VISION edit in the human's wording, C12 amendment in the collective-stack ledger, tell system-one P26.

## Friction

- 2026-12-13: auto-merge is off on this repository, so every plan PR and slice merges by hand.

## Suite time
