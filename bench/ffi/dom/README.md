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

## Results

Linux arm64 (Neoverse-V3), Chromium 158.0.8127.36 followed by Firefox
160.0.1, headless. Each timing is the median [min, max] of six trials.
Cold times come from the replay trials. No trace or profiler ran during
measurement. The publisher uses stock aioquic 1.3.0 with a pinned ECDSA
certificate whose subject alternative name includes the loopback IP.

| Reader | JS Brotli bytes | WASM Brotli bytes | Total |
| --- | ---: | ---: | ---: |
| Hand-written with `@moq/net` | 798 | — | 798 |
| rust2-ts | 2,194 | — | 2,194 |
| rust2-wasm | 7,052 | 37,558 | 44,610 |

| Browser | Reader | Cold ms | Replay µs/frame |
| --- | --- | ---: | ---: |
| Chromium | @moq/net | 1.538 [1.055, 1.650] | 4.526 [4.247, 4.735] |
| Chromium | rust2-ts | 1.802 [1.550, 1.965] | 15.685 [15.189, 15.876] |
| Chromium | rust2-wasm | 5.060 [4.955, 5.370] | 8.331 [8.130, 8.446] |
| Firefox | @moq/net | 39.830 [32.460, 47.180] | 4.449 [4.256, 4.500] |
| Firefox | rust2-ts | 45.940 [40.580, 51.140] | 11.506 [11.180, 11.636] |
| Firefox | rust2-wasm | 92.440 [79.880, 102.000] | 10.951 [10.858, 11.042] |

| Browser | Reader | Frame p50 ms | Frame p95 ms | CPU ms/frame |
| --- | --- | ---: | ---: | ---: |
| Chromium | @moq/net | 0.702 [0.695, 0.710] | 0.810 [0.785, 0.840] | 1.083 [0.667, 1.200] |
| Chromium | rust2-ts | 0.718 [0.710, 0.755] | 0.893 [0.855, 0.950] | 1.133 [1.100, 1.200] |
| Chromium | rust2-wasm | 0.730 [0.710, 0.760] | 0.905 [0.825, 1.020] | 1.133 [0.700, 1.167] |
| Firefox | @moq/net | 1.020 [0.980, 1.600] | 2.710 [2.040, 6.680] | 5.317 [4.933, 7.167] |
| Firefox | rust2-ts | 1.060 [0.940, 1.540] | 2.680 [2.440, 4.300] | 5.300 [4.933, 6.967] |
| Firefox | rust2-wasm | 1.050 [0.900, 1.660] | 2.480 [2.040, 6.460] | 5.267 [4.633, 6.900] |

All 360,000 replay frames and 10,800 timed pipeline frames passed.
Chromium delivered 329–333 fragments per 300 frames and Firefox 323–406.
Firefox reported an SWGL default framebuffer warning but passed Canvas
readback. CPU sums threads across cores and can exceed elapsed time.

## Crate split

Ship whole `moq-net` and compute or unsafe crates via `rust2-wasm` first.
For a separately loaded safe Rust reader or DOM state machine, prefer
`rust2-ts` when download size and startup matter. Here it saved 42,416
compressed bytes and roughly 3 ms in Chromium and 47 ms in Firefox at
cold start. A page already loading WASM may share those costs.

WASM beat translated Rust on three-fragment replay in both browsers.
The translated reader's replay took about 2.2% of its median live frame
time in Chromium and 1.1% in Firefox. The two Rust routes' live latency
and CPU ranges overlap in both browsers. Keep existing hand-written
`@moq/net` glue where practical. It was smallest and fastest in replay.
Measure a whole crate before moving it across the boundary, especially
when its futures suspend or the browser can batch multiple frames.
