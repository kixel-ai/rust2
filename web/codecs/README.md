# rust2-web-codecs

Browser WebCodecs for crates a [rust2-ffi](../../ffi/README.md) web module runs, over
[rust2-web-host](../host/README.md): a `wasm32-wasip1` build with no wasm-bindgen and no
web-sys, and no pixel copy unless asked for.

- `VideoDecoder`, `VideoEncoder`, `AudioDecoder`, and `AudioEncoder` each split as `new()`
  makes them: the input configures the codec, queues what it works on, and flushes or resets
  it, and the output (`VideoDecoded`, `VideoEncoded`, `AudioDecoded`, `AudioEncoded`) takes
  what it made in order through `poll_next` or `next`. The browser's callbacks never reach
  Rust: the runtime queues each output and wakes the output's task. `queue_size` and
  `dequeue` hold a producer to the codec's pace. Dropping either half closes the codec.
  Dropping the output also closes each output not yet taken. Dropping the input leaves them
  to take, and then the output ends.
- `VideoFrame` and `AudioData` are the browser's own objects, often on the GPU. Each closes as
  Rust drops it and converts to and from `Js<class::VideoFrame>` or `Js<class::AudioData>`,
  which an export takes or returns by token, so a decoded frame reaches a canvas, WebGPU, or
  a `MediaStream` as itself. `info()` reads its attributes, and its pixels or samples reach
  Rust's memory only by `copy_to`. `EncodedVideoChunk` and `EncodedAudioChunk` are handles
  the same way, copied out by `copy_to` or `to_vec`.
- Configs, encode options, and attributes cross as the JSON of the WebIDL dictionaries they
  are. Every member the browser takes is here: H.264 with avcC or Annex B, HEVC, VP8, VP9,
  AV1, Opus, AAC, hardware acceleration, latency mode, bitrate and its mode, scalability
  mode, color space, and alpha. An enum member this crate does not name reads as `Other`
  and goes back as it came.
- What the browser throws, or reports to a codec's error callback, is an `Error` whose
  `kind()` is the `DOMException` name, never an abort.

The binding's runtime implements the host module `rust2-web/codecs@1` in
[`ffi/wasm/runtime/host.ts`](../../ffi/wasm/runtime/host.ts). Unloading the module closes
every codec, `VideoFrame`, and `AudioData` Rust still held, as each token the host module
gave Rust says. Off the web no handle exists, so the crate builds for every target, and each
call making a codec, frame, audio, or chunk fails there as a `NotSupportedError`.

`ffi/fixtures/codecs` exercises it on Node, which has no WebCodecs (`just ffi test
web_codecs`), and in headless Chromium, Firefox, and WebKit (`just ffi browsers`). Chromium
and Firefox round-trip H.264 (avcC and Annex B), VP8, VP9, AV1, and Opus through Rust's
memory. Playwright's WebKit build round-trips VP8 and Opus with the bench shell's GStreamer
plugins, and the check confirms which other codecs it lacks.
