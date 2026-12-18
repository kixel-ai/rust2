# rust2-web-host

Typed JavaScript objects and promises for crates a [rust2-ffi](../../ffi/README.md) web module
runs: a `wasm32-wasip1` build with no wasm-bindgen, whose generated binding holds each value
Rust holds of JavaScript in its runtime's token table.

- `Js<C>` is an owned object of the JavaScript class `C`, a `Class` naming its global
  constructor, declared with `class!` or by hand, such as the built-in `ReadableStream`,
  `WritableStream`, `OffscreenCanvas`, `MessagePort`, `WebTransport`, `VideoFrame`, and
  `AudioData`. A `pub` function taking `Js<C>` or `&Js<C>`, or returning `Js<C>`, crosses the
  object by token, checked by `instanceof` as it crosses in; only the web binding exports it.
  Dropping it releases the token, and for a class whose `Class::CLOSE` is set, such as
  `VideoFrame`, calls `close()` first, cloning it through `clone()`.
- `JsHandle` is an owned value of any type, and `JsRef` a borrow of either, which a host
  import takes by token; `JsHandle::cast` checks a class.
- `JsPromise` awaits a `Js<Promise>` as a future of its value or its rejection's reason. It
  subscribes as it is made, is woken on a microtask, never inside a call into the module,
  and dropping it before it settles unsubscribes, cancelling a `std.Call` no other watch
  of this module still watches, so it
  composes with a deadline on the module's clock, as `kio::clock::timeout` arms one.

Each value is a token the binding's runtime implements through the host modules
`rust2-web/handle@1` and `rust2-web/promise@1` (see
[`ffi/wasm/runtime/host.ts`](../../ffi/wasm/runtime/host.ts)); the export ships only those
a module reaches. A crate adding a Web API declares its own typed imports of a host module
the runtime implements, as [rust2-web-codecs](../codecs/README.md) does `rust2-web/codecs@1`,
and the export refuses one it does not at the call reaching it. A token a host module gives
Rust of what no collection frees in time, such as a codec, closes it if the module unloads
while Rust still holds it, as does each `Js<C>` Rust owns of a `Class` whose `CLOSE` is
true; a lent object, or a `JsRef::to_owned` of one, stays the lender's. Off the web no token
exists, so the crate builds for every target, and a native binding of an export never holds
one.

`ffi/fixtures/host` exercises it on Node, Deno, and Bun (`just ffi test web_host`) and in
headless Chromium, Firefox, and WebKit (`just ffi browsers`).
