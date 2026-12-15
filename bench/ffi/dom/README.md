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
frame freely. Each route hands the pending read Promise to the group reader.
Rust awaits a boxed future for each fragment. The WASM binding holds the
JavaScript Promise in its handle table and wakes Rust on settlement.
The TypeScript adapter uses a poll function and cloned waker. The
hand-written reader awaits the same Promise directly. The page retains
the stream, WebCodecs and Canvas objects. This measures the async
framing slice of a subscriber, excluding session setup, congestion and
playout buffering. The fixture accepts only this two-byte length and
fragments ending at or before a frame boundary.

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
  background browser work. Subtract start counters by process identity
  for processes alive at the end. Children that exited during the trial
  contribute no time. Linux counters have 10 ms granularity per process,
  so small CPU differences (around 0.1 ms/frame) are inconclusive.
- Replay uses the same group and packet without transport or rendering.
  Each of 10,000 iterations splits after byte 1 and byte 1,200, awaits all
  three calls with resolved Promises and checks completion, length and a rotating payload byte.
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
| Hand-written with `@moq/net` | 807 | — | 807 |
| rust2-ts | 2,427 | — | 2,427 |
| rust2-wasm | 7,364 | 38,112 | 45,476 |

| Browser | Reader | Cold ms | Replay µs/frame |
| --- | --- | ---: | ---: |
| Chromium | Hand-written | 1.522 [1.265, 2.515] | 4.758 [4.543, 5.349] |
| Chromium | rust2-ts | 2.067 [1.695, 3.120] | 17.467 [17.040, 18.016] |
| Chromium | rust2-wasm | 6.555 [5.880, 17.715] | 20.583 [19.723, 25.247] |
| Firefox | Hand-written | 47.140 [32.740, 49.860] | 6.969 [6.394, 7.362] |
| Firefox | rust2-ts | 38.140 [23.020, 56.620] | 17.241 [16.592, 35.370] |
| Firefox | rust2-wasm | 89.800 [81.440, 264.580] | 24.178 [22.834, 34.350] |

| Browser | Reader | Frame p50 ms | Frame p95 ms | CPU ms/frame |
| --- | --- | ---: | ---: | ---: |
| Chromium | Hand-written | 0.738 [0.715, 1.095] | 1.005 [0.875, 2.260] | 1.133 [0.767, 1.433] |
| Chromium | rust2-ts | 0.742 [0.725, 1.210] | 0.968 [0.920, 4.085] | 1.150 [0.767, 1.633] |
| Chromium | rust2-wasm | 0.792 [0.760, 0.980] | 1.042 [0.985, 1.665] | 1.117 [0.933, 1.333] |
| Firefox | Hand-written | 0.880 [0.840, 0.940] | 2.250 [2.040, 2.440] | 4.700 [4.067, 5.333] |
| Firefox | rust2-ts | 0.920 [0.860, 2.200] | 2.410 [2.140, 9.940] | 4.883 [4.500, 8.267] |
| Firefox | rust2-wasm | 0.890 [0.860, 1.020] | 2.480 [2.200, 2.720] | 4.800 [4.033, 5.333] |

All 360,000 replay frames and 10,800 timed pipeline frames passed.
Chromium delivered 329–555 fragments per 300 frames and Firefox 326–387.
Firefox reported an SWGL default framebuffer warning but passed Canvas
readback. CPU sums threads across cores and can exceed elapsed time.

## Crate split

Ship whole `moq-net` and compute or unsafe crates via `rust2-wasm` first.
For a separately loaded safe Rust reader or DOM state machine, prefer
`rust2-ts` when download size and startup matter. Here it saved 43,049
compressed bytes. A page already loading WASM may share those costs.

The two Rust routes' live latency and CPU ranges overlap in both browsers.
The hand-written fixture using the `@moq/net` decoder was smallest and
fastest in replay. Measure a whole crate before moving it across the
boundary, especially when the browser can batch multiple frames.
