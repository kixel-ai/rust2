# Browser frame delivery

Run from the repository root on Linux with loopback TCP and UDP available.

```sh
nix develop .#bench --command quest gate bash bench/ffi/dom/build.sh
```

The runner builds both translations of [one Rust group reader](src/lib.rs),
bundles the [hand-written reader](net.ts) with the QUIC decoder from
`@moq/net` at [the TS fixture pin](../../../nightly/ts/fixtures/model/Cargo.toml),
and checks the trace in native Rust. Each browser gets all six permutations
of the three routes, a fresh profile per route per trial. Chromium uses the
same sandbox exception as the [local benchmark launcher](../../../ffi/moq/bench/launch.ts).
Use only trusted sources. Generated files and browser logs live under `.tmp/dom`.

After the build, run either component separately with `python bench/ffi/dom/run.py`
for the pipeline or add `--replay-only` for the controlled comparison. Both
accept `--browser chromium` or `--browser firefox` in the gated bench shell.

## Workload

A loopback WebTransport publisher sends one untimed MoQ Lite-06 group body
after the group header. Each frame has a two-byte QUIC length and the same
6,278-byte VP8 keyframe (FFmpeg testsrc2, 320×180). One credit at a time
keeps reads from spanning frames while letting the browser split each
frame freely. Each read passes a Uint8Array to the group's async push
and awaits its result. The JS adapter owns the stream, WebCodecs objects
and Canvas on all routes. The Rust future is immediately ready, so this
measures the binding's ready path and the translated runtime's spawn,
without a pending Rust I/O wake. The benchmark covers the framing slice
of a subscriber, excluding session setup, congestion and playout buffering.

- Cold milliseconds run from dynamic import over uncached loopback HTTP
  through group creation and the first complete local packet. This includes
  WASM fetch, compile and instantiation. The server sends uncompressed files.
- Frame latency runs from sending credit through constructing an
  EncodedVideoChunk, decoding, drawing the VideoFrame and reading a pixel
  back from Canvas. After 20 warmups each trial records 300 frames.
  Every frame must match the source payload, dimensions and timestamp,
  with a nonblank pixel. A mismatch fails the run.
- CPU is the change in browser process tree user and system time over
  those 300 frames, divided by 300. It includes payload verification and
  background browser work. Short-lived children can escape sampling.
- Replay uses the same group and packet without transport or rendering.
  Each of 10,000 iterations splits after byte 1 and byte 1,200, awaits all
  three calls and checks completion, length and a rotating payload byte.
  Its cost relative to frame latency gives scale, not a breakdown of the
  live run, whose read boundaries vary.
- Size counts each minified ES module and release WASM (`opt-level=s`)
  separately at Brotli quality 11. Exclude the common timing page, server
  and test data. These are incremental standalone readers, not whole crates.

## Results so far

| Reader | JS Brotli bytes | WASM Brotli bytes | Total |
| --- | ---: | ---: | ---: |
| Hand-written with `@moq/net` | 798 | — | 798 |
| rust2-ts | 2,197 | — | 2,197 |
| rust2-wasm | 7,052 | 37,568 | 44,620 |

Chromium 158 rejected the loopback WebTransport handshake before any
frame arrived. This happened both with aioquic 1.3.0's draft-02 settings
and with the newer session limits advertised. The partial comparison
cannot settle the crate split.

Linux x86-64, Chromium 158.0.8127.36 and Firefox 160.0.1. Each cell is
the median [min, max] across six trials. The separate replay and Firefox
pipeline runs overlapped on a shared host. Treat differences within the
spread as inconclusive. No profiler was attached.

| Browser | Reader | Cold ms | Replay µs/frame |
| --- | --- | ---: | ---: |
| Chromium | @moq/net | 15.43 [6.88, 54.57] | 14.07 [9.41, 18.02] |
| Chromium | rust2-ts | 19.13 [6.42, 25.55] | 33.64 [21.57, 67.77] |
| Chromium | rust2-wasm | 44.21 [23.74, 62.69] | 36.43 [19.20, 65.00] |
| Firefox | @moq/net | 116.29 [38.84, 171.78] | 11.23 [6.80, 19.84] |
| Firefox | rust2-ts | 33.79 [10.52, 152.94] | 16.64 [10.83, 36.14] |
| Firefox | rust2-wasm | 136.30 [69.68, 397.72] | 16.35 [12.20, 21.04] |

| Firefox reader | Frame p50 ms | Frame p95 ms | CPU ms/frame |
| --- | ---: | ---: | ---: |
| @moq/net | 3.13 [1.60, 5.84] | 14.62 [9.26, 23.08] | 8.90 [7.23, 9.73] |
| rust2-ts | 3.33 [2.10, 5.66] | 13.91 [8.42, 25.78] | 9.87 [6.83, 10.73] |
| rust2-wasm | 4.76 [2.08, 6.56] | 20.86 [8.08, 29.62] | 9.12 [4.90, 9.93] |

All 360,000 replay frames and 5,400 timed Firefox frames passed validation.
Firefox delivered 347–411 fragments per 300 frames. CPU sums browser
threads across cores, so it can exceed elapsed time per frame. Firefox
reported an SWGL default framebuffer warning but Canvas readback passed.
Median three-fragment replay cost was 0.36%, 0.50% and 0.34% of the
respective Firefox median frame latencies. The ranges overlap on each
pipeline metric. Keep compute in WASM as planned. The smaller standalone
translated reader warrants testing for DOM orchestration, but this data
doesn't establish a latency advantage or price a shared WASM module.
