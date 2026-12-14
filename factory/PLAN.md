# Plan

Kept by the deputy (`/deputy`). The factory's process: `.claude/factory/README.md`.

## In flight

## Sketched

## Done

## Deputy decisions
- 2026-12-14 (Deputy Paper) S515: builder Claude (no codex_env, as S496), reviewer Codex; merged on r1 approve 0/0. Sketched without own spec-check.

- 2026-12-13 (Deputy Scissors): S490 built on option (a) of Q-S490 (buffered records, `mods:gateway@0.1.0`) while the human's answer is pending.
- 2026-12-13 (Deputy Scissors): the 2026-12-08 hold is met (watane async-first A2 and A3 done); S490 depends on no host stream or durable request beyond 0.2.0 as built.

## Human answers

- 2026-12-13 on Q-S490 (gateway#8): "I'm okay with moving forward with (a) if it is already built." The interface block leaves `design/VISION.md` for TECHNICAL ("a vision shouldn't contain technical details"); the sync session makes that edit.

- 2026-12-08 (the human, relayed by the sync session): **hold: watane async redesign** ("It's async design first, then safety can come after."). Until watane's design document lands, sketch no slice that adds to or depends on watane host streams (host TECHNICAL 19.2), the call limits (6.2, 6.3), host durable requests (19.6) or system-one's start/poll/expiry. The streaming part of watane#480 waits on the design; its vault and scope parts do not.
## Waiting on the human


## Friction

- 2026-12-13: auto-merge is off on this repository, so every plan PR and slice merges by hand.

## Suite time
