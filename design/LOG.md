# Log of spec changes

A record, newest first: never cite it as a rule.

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
