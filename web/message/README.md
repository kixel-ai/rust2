# rust2-web-message

Typed `postMessage` with transferable JavaScript objects for crates a
[rust2-ffi](../../ffi/README.md) web module runs, over [rust2-web-host](../host/README.md) with
no wasm-bindgen and no web-sys, ported from `kixelated/web-rs`'s `web-message`.

```rust
use rust2_web_host::Js;
use rust2_web_message::{Message, Receiver, VideoFrame, Worker, post};

#[derive(Message)]
enum Command {
    Connect { url: String },
    Frame { keyframe: bool, frame: Js<VideoFrame> },
    Close,
}

async fn run(worker: Js<Worker>, frame: Js<VideoFrame>) -> Result<(), rust2_web_message::Error> {
    let mut replies = Receiver::<Command>::new(&worker);
    // Transfers the frame: Rust holds no handle to it after the post.
    post(&worker, Command::Frame { keyframe: true, frame })?;
    let _reply = replies.recv().await?;
    Ok(())
}
```

- A `Message` packs into a `Value`, the plain JavaScript value it posts as, and unpacks from
  one that arrives, failing with where and why on a value of another shape. A value of the
  Rust type returns exactly: `bool`, `f64`, `f32`, and integers to 32 bits as numbers, `u64`,
  `i64`, `u128`, and `i128` as `bigint`s, `String` and `char` as strings, `None` as `null`,
  `Vec<u8>` as a `Uint8Array`, any other `Vec` as an array, and `Box` as its value. `Option<Option<T>>` is a compile error, as
  `Some(None)` would return as `None`.
- `#[derive(Message)]` packs a struct as an object of its fields by their Rust names, a tuple
  struct as an array, a newtype as its field, and a unit struct as `null`; an enum's unit
  variant as its name, and any other as an object of one key, its name, holding its fields.
  A key a struct lacks is ignored.
- A `Js<C>` of a `Transferable` class, `ArrayBuffer`, `MessagePort`, `ReadableStream`,
  `WritableStream`, `TransformStream`, `VideoFrame`, `AudioData`, `OffscreenCanvas`, or
  `ImageBitmap`, is transferred, not copied. `post` consumes the message, so Rust holds no
  handle to what the post detached; a post `postMessage` refuses, as for a detached buffer,
  drops the message, closing what closes, such as a `VideoFrame`. An object of one of those
  classes that arrived is transferred again too, so a `Value` forwards a `MessagePort` and
  moves an `ArrayBuffer`. Any other object a `Value` holds, a `Handle::clone_of` one or
  another that arrived, such as a `Uint16Array`, posts as a structured clone, and the
  sender's closes after, as Rust drops it.
- `post` sends to a `Target`: a `MessagePort`, such as an `AudioWorkletNode`'s `port`, a
  `Worker`, or, inside a dedicated worker, its own `scope()`. A `Receiver` listens as it is
  made, starting a port, and is a cancel-safe queue of what arrives, woken on a microtask,
  never inside a call into the module. Dropping it, or unloading the module, removes its
  listener and drops what arrived unread.
- What arrives that no `Value` holds fails to unpack as `Unreadable`: a cycle, one array, object,
  or transferable object in two places, such as `[buf, buf]` (which Rust would hold two
  owners of), nesting deeper than `DEPTH`, a string with a lone surrogate, a
  `bigint` of 2^128 or more, or a `messageerror`. A `VideoFrame` or `AudioData` such a
  message holds is closed, as is one arriving once the module aborted. One inside an object
  Rust holds by handle, such as a `Map`, is left to the garbage collector. `post` refuses a message nesting deeper than `DEPTH` too.
- `buffer` copies bytes into a new `ArrayBuffer`, and `bytes` copies one's out, for bytes a
  `Js<ArrayBuffer>` carries without copying.

It imports the host module `rust2-web/message@1`, which
[`ffi/wasm/runtime/host.ts`](../../ffi/wasm/runtime/host.ts) implements: a message crosses it
as bytes `src/value.rs` writes and reads, and the objects it holds as tokens. Off the web no
token exists, so the crate builds for every target, where `scope()` is `None`.

`ffi/fixtures/message` exercises it across a `MessageChannel` on Node, Deno, and Bun
(`just ffi test -E 'test(=web_message)'`), and in headless Chromium, Firefox, and WebKit
across a real `Worker` running the module too, transferring an `ArrayBuffer`, a
`MessagePort`, a `ReadableStream`, a `VideoFrame`, and an `OffscreenCanvas` both ways
(`just ffi browsers`).
