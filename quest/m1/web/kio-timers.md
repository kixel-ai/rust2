# [M] kio timers in the web module

## Goal

In the web module, anything that arms a kio timer, such as `Server.acceptSession` with its
default deadline, works in browsers, Node, Bun and Deno instead of panicking with "there is
no reactor running".

## Plan

The stand-in turns on kio's `runtime` feature, as moq-ffi does, and its timers need a Tokio
reactor the web module never runs. [The caller-size subscriber](https://github.com/kixel-ai/rust2/pull/1277)
works around it with `Server.withTimeout(server, undefined)`.

Decided with the maintainer on 2026-12-04, in /quest-import:

- ✅ Route kio's deadlines through the web module's own deadline queue, which the web
  driver's poll already reports, rather than through a Tokio reactor. The deadline context
  must exist during future creation and every future poll, not only once a session's
  `Driver` exists: `Server.acceptSession` resolves before the caller receives the `Driver`,
  so with no handshake traffic its deadline has to wake the pending accept on its own. Keep
  the existing Wasm target
  ([#851](https://github.com/kixel-ai/rust2/pull/851#issuecomment-6935375951)). Rejected: a
  separate `setTimeout`-backed timer system beside the scheduler; refusing timer-arming APIs
  on the web.
- [kio's clock contract](https://github.com/moq-dev/moq/blob/main/rs/kio/src/clock/mod.rs)
  says turning off `runtime` alone still leaves ambient waits panicking unless an alternate
  deadline context is installed. Check both the feature graph and that context.
  Changes kio itself needs are filed in moq-dev/moq.

Verify with a deterministic clock: an accept's expiry with no handshake traffic and no driver yet, success before expiry, and
cancellation without a lingering wake. Node and Deno run in `just ffi test`, browsers in the
nightly lane.

## Closes

- [#1279](https://github.com/kixel-ai/rust2/issues/1279)
