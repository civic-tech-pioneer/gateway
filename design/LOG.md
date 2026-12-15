# Log of spec changes

A record, newest first: never cite it as a rule.

## 2026-12-15: vision proposals approved

Merlijn, asked to approve the vision wording of the open spec rollout PRs: "merge all of them"

- proposed for VISION: the rewrite of 2026-12-14 (answer: yes, 2026-12-15)

## 2026-12-14: vision proposals after the fresh-reviewer template check

Three rounds of a fresh reviewer (given only the template and the visions) found sentences that
said how, goals written as features, and part or technology names; each was reworded, still as a
proposal for the human. Left for the human: a "why now" sentence in Why, and Trade-offs (a should).
Non-goal lines that were the human's own wording in the former vision keep it.

## 2026-12-14: vision on the project template (proposed, awaiting the human)

The vision rewritten from the project VISION template of the spec skills (plugin 0.1.35). The
former text, with the human's words and dates, is kept whole in `NOTES.md`. Its decisions were
already rules in FUNCTIONAL and TECHNICAL. Each new or reworded sentence is a proposal for the
human, listed in the rollout PR:

- proposed for VISION: the statement (new, from "Owns")
- proposed for VISION: Why, the human's words of 2026-12-02 restated without the quote
- proposed for VISION: goals V1 to V4 (new ids, from "Who", "Owns" and the decisions)
- proposed for VISION: non-goals VB1 to VB4 (the former "Never" lines, words unchanged)
- proposed for VISION: Priorities (the former "Order of work" without the done step 0 and the
  watane and system-one details)
- proposed for VISION: Success (new)
- proposed for VISION: Later, kinds of credential (from "Routes")
- FUNCTIONAL areas now serve V1 to V4 and VB1 to VB3 in place of quoted vision sections

## 2026-12-14: split check

- split check: none (coupling: the one candidate, the scripted fake, shares the URL reading, the
  scope rule, the request checks and the `send` interface with the gateway byte for byte, so more
  crosses the line than stays on the fake's side; complexity: the whole mod, 33 requirements and
  eight TECHNICAL sections, is read whole by any slice)

## 2026-12-14: adopted by spec-adopt

Adopted by spec-adopt (plugin 0.1.35), in the spec rollout PR: `[spec]` in `factory/config.toml`
(levels, and `records` for slice ids, review rounds and this repository's issue numbers); watane's
`F-VAULT-4` cited in backticks. The vision had no goal ids: the goals V1 to V4 and the non-goals
VB1 to VB4 are proposed with the vision on its template, and the FUNCTIONAL areas cite them in the
same commit.

## 2026-12-13: the vision's interface in plain words

The human, in watane's sync session, on the proposal to replace this VISION's WIT block with plain words and to reword the never line as "Never one vendor's protocol: requests are standard web requests.", answered: "agree with the rest". They also said: "a vision shouldn't contain technical details".

- The interface paragraph: the WIT block replaced by what the gateway does and refuses, in plain words; the signature stays in `spec/TECHNICAL.md` section 2, unchanged.
- The never line "the request is a `wasi:http` request" reworded to "requests are standard web requests". No meaning changes.

## 2026-12-08: forwarding in watane's async-first form

The human, in watane's sync session, on [watane#527](https://github.com/civic-tech-pioneer/watane/issues/527)
(the proposed edit of this VISION's forwarding lines after watane's async-first design S434,
[watane#523](https://github.com/civic-tech-pioneer/watane/pull/523)):

> Yes, edit it

- Decision "The interface and streaming" changed (vision, proposed and approved): the gateway sends
  with `wasi:http@0.3`, sets the credential header itself, and answers
  `send: async func(request) -> result<response, error>` with `wasi:http` types, copying the
  upstream body and dropping `set-cookie`. It replaces `start` returning a stream id, forwarding with
  defer and resume (host 19.2), and the `stream-sink` export a consumer needed. The note on the
  hand-off of the host stream goes with host streams.
- "Never one vendor's protocol" and "Provides and consumes" changed (inferred): they named
  `https-stream` and host streams, which S434 removes.
- Added (inferred, from S434 section 5): the gateway is built on `watane:host@0.2.0` directly.
