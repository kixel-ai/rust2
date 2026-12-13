# Baseline Wasm SIMD for the web module

`rust2-ffi`'s web module builds for `wasm32-wasip1` with rustc's default features, which leave
out `simd128`. This measures moq's module built with `-Ctarget-feature=+simd128` against it:
size, instructions, and each engine's cold start and wall times. [`simd128.sh`](simd128.sh)
reruns it, its second argument the wall times' rounds (7 by default):

```bash
quest gate --timeout 4h nix develop .#bench --command bench/ffi/simd128.sh .tmp/simd128 7
```

The flag goes in `CARGO_TARGET_WASM32_WASIP1_RUSTFLAGS`, which reaches both the exporter's
check of the module and the module's build, but not the exporter's own host build. The
exporter's proof records the target's features as the check saw them (`TARGET_FEATURE` in the
export's `build.rs`), so a build with a feature the check lacked, or lacking one it had, is
unproven, and the script fails unless the proof records `simd128`.

## Results

Size and instructions measured 2026-12-12 at rust2 `6e24c7386` and the default moq pin, on an AMD Ryzen 9 9950X
(16 cores, 32 threads) shared with other agents, under a load average between 16 and 26.
This predates [#1624](https://github.com/kixel-ai/rust2/pull/1624)'s checked TypeScript std
wrappers, which change the web binding's glue; both variants share a base, so the changes hold.

### Size

A module "stripped" has no custom section, its names among them; brotli is at quality 11.
"SIMD instructions" counts each instruction on a `v128` or a lane shape in the stripped module.
`opt-level "s"` is what the release builder ships, and opt-level 3 the bench's.

| module | variant | raw | stripped | brotli | SIMD instructions |
|---|---|---:|---:|---:|---:|
| opt-level "s" | base | 20,552,568 | 16,553,765 | 2,711,154 | 0 |
| opt-level "s" | simd128 | 20,339,877 | 16,337,550 | 2,687,191 | 48,814 |
| opt-level 3 | base | 30,465,014 | 27,840,394 | 3,651,018 | 0 |
| opt-level 3 | simd128 | 29,976,174 | 27,348,762 | 3,615,123 | 131,324 |

The shipped module shrinks 1.3% stripped and 0.9% brotli'd: LLVM folds runs of scalar loads,
stores, and compares into fewer 16-byte ones. Of its SIMD instructions, 44,312 (91%) are
`v128.load` and `v128.store`, inline copies of values such as structs and enums, and most of
the rest are 16-byte compares (`i8x16.eq`, `i8x16.ne`, `v128.any_true`, `i8x16.all_true`). std is
`wasm32-wasip1`'s prebuilt one, without `simd128`, so only moq's crates and their
dependencies change.

### Instructions

ts-node's count of each case under Valgrind ([Instruction counts](README.md#instruction-counts)),
V8 running the opt-level 3 module. Two runs of the script agree within 0.03% per case.

| case | base | simd128 | change |
|---|---:|---:|---:|
| call | 206,087,011 | 206,098,619 | +0.01% |
| getter | 205,665,122 | 205,660,760 | -0.00% |
| loop | 6,792,011,091 | 6,786,391,615 | -0.08% |
| object | 630,529,544 | 626,021,581 | -0.71% |
| payload-byte | 21,205,759 | 21,205,759 | +0.00% |
| ready | 3,717,625,933 | 3,742,340,174 | +0.66% |
| ready-read[16] | 1,706,888,443 | 1,701,699,707 | -0.30% |
| ready-read[64] | 1,627,748,235 | 1,622,371,844 | -0.33% |
| ready-read[100] | 1,952,107,144 | 1,946,814,864 | -0.27% |
| ready-read[256] | 1,896,068,711 | 1,890,765,510 | -0.28% |
| ready-read[1024] | 1,959,112,610 | 1,954,020,562 | -0.26% |
| ready-read[4096] | 2,395,608,465 | 2,389,977,625 | -0.24% |
| ready-read[16384] | 3,856,009,643 | 3,852,376,939 | -0.09% |
| ready-read[65536] | 3,779,738,640 | 3,778,882,931 | -0.02% |
| ready-read[262144] | 3,189,414,820 | 3,189,239,121 | -0.01% |
| ready-read[1048576] | 645,008,808 | 620,169,809 | -3.85% |
| record | 301,167,628 | 301,200,998 | +0.01% |
| stamped | 1,792,163,049 | 1,798,435,207 | +0.35% |
| throughput[100] | 5,410,319,265 | 5,396,813,330 | -0.25% |
| throughput[1024] | 7,423,624,219 | 7,426,776,796 | +0.04% |
| throughput[16384] | 443,353,979 | 438,443,889 | -1.11% |
| throughput[65536] | 314,027,877 | 313,470,229 | -0.18% |
| throughput[1048576] | 289,713,440 | 284,888,584 | -1.67% |
| woken | 7,325,417,694 | 7,314,742,624 | -0.15% |
| write | 661,975,986 | 662,242,836 | +0.04% |

All but four cases are within 0.7%: a call's cost is the boundary's, which SIMD leaves alone,
and bulk copies are already `memory.copy` from `bulk-memory`, which rustc enables by default.
The cases moving the most bytes per call gain most: `throughput[16384]` 1.1%, and the 1 MiB
cases 1.7% and 3.9% (`object` gains 0.71%).

### Wall times

Measured 2026-12-13 at rust2 `9bf727830` and the default moq pin, on an Intel Xeon 6973P-C
(64 threads) shared with other agents: the shipped `opt-level "s"` module of each variant on
Node 24.22, Deno 2.9, Bun 1.4 (JavaScriptCore), Chromium 158, Firefox 160, and WebKit
(Playwright's WPE build, standing in for Safari), all of which compile and run the `simd128`
module.

Each process runs one program once, so nothing it compiled earlier is cached:
[`cold.ts`](/ffi/moq/bench/caller/cold.ts) times `WebAssembly.compile` of the module's bytes,
the binding's `load` of it (instantiation and the binding's checks), the
[codec caller](/ffi/moq/bench/caller/codec.ts)'s path once on the loaded module, and the median of
its next 100 runs; [`export.ts`](/ffi/moq/bench/export.ts) times each case's second round, per
call. The host was busy, so either variant's own medians drift with its load over the minutes
between rounds. Each round instead runs both variants back to back, alternating which goes
first, and "change" is the median of the rounds' simd128/base ratios, with their range beside
it; `mbps:*` cases are throughputs, in MB/s, so for them a rise is a speedup. "Every round"
names the faster variant's direction when all 7 rounds agree, which noise alone does for a
case 1 time in 128 each way. The load average is the 1-minute one at each round's start.

No engine regresses past its noise. Of the 174 engine and case pairs, 3 are slower in every
round, against about 1.4 expected by chance (3 or more happen by chance 1 time in 6):
`ready-read:16` on Node (+6.2%), `ready-read:4096` on Bun (+2.5%), and `write` on Chromium
(+6.4%). None is backed by its neighbors or by instructions: the other small reads on Node and
the other writes on Chromium are flat, and V8's instruction count of both cases is flat
(−0.30% and +0.04% in [Instructions](#instructions)). No throughput's rounds agree: Deno's
`mbps:1024` median is −21% and its `mbps:16384` +55%, but their rounds range from −32% to
+19% and −30% to +75%. Compile and instantiation move by under 3.5% either way on every engine
but Deno's compile, +5.1% over rounds from −3% to one outlier's +3,585%. So the published
module keeps `simd128`. Every call crosses the web binding's checked boundary: the module's
`PROVEN` (set since [#1731](https://github.com/kixel-ai/rust2/pull/1731)) is read only by the
Python and Kotlin bindings, so the web binding has no leaf fast path, proven or not. A cheaper
boundary would leave more of each case's time to the module's own code.

#### node

7 rounds, load average 6–17.

| case | base | simd128 | change | rounds' range | every round |
|---|---:|---:|---:|---:|---|
| compile | 29.1 ms | 29.2 ms | +0.6% | -4% to +2% |  |
| instantiate | 8.17 ms | 8.49 ms | +1.5% | -2% to +6% |  |
| codec first | 33.8 ms | 33.6 ms | -0.3% | -2% to +1% |  |
| codec warm | 0.841 ms | 0.845 ms | +0.5% | -2% to +2% |  |
| call | 184 ns | 184 ns | -0.1% | -2% to +8% |  |
| getter | 189 ns | 191 ns | +1.1% | -2% to +4% |  |
| record | 236 ns | 238 ns | +1.0% | -3% to +5% |  |
| object | 616 ns | 609 ns | -0.5% | -5% to +3% |  |
| stamped | 886 ns | 854 ns | -2.9% | -5% to +2% |  |
| write | 550 ns | 549 ns | -1.5% | -4% to +5% |  |
| ready | 2,615 ns | 2,580 ns | +1.4% | -4% to +3% |  |
| woken | 6,635 ns | 6,853 ns | +2.0% | -5% to +22% |  |
| loop | 7,103 ns | 7,372 ns | +4.5% | -4% to +8% |  |
| mbps:100 | 33.2 MB/s | 35.8 MB/s | +3.9% | -24% to +33% |  |
| mbps:1024 | 332 MB/s | 332 MB/s | +0.6% | -20% to +10% |  |
| mbps:16384 | 1,227 MB/s | 1,162 MB/s | -4.4% | -17% to +11% |  |
| mbps:65536 | 1,657 MB/s | 1,721 MB/s | +3.7% | -17% to +47% |  |
| mbps:1048576 | 2,688 MB/s | 2,138 MB/s | -1.5% | -23% to +6% |  |
| payload-byte | 1.98 ns | 1.99 ns | +0.1% | -2% to +0% |  |
| ready-read:16 | 2,091 ns | 2,221 ns | +6.2% | +3% to +30% | slower |
| ready-read:64 | 2,038 ns | 2,220 ns | +3.7% | -4% to +13% |  |
| ready-read:100 | 2,947 ns | 2,941 ns | -0.6% | -5% to +1% |  |
| ready-read:256 | 3,061 ns | 3,052 ns | +0.2% | -6% to +1% |  |
| ready-read:1024 | 3,488 ns | 3,553 ns | +1.2% | -2% to +6% |  |
| ready-read:4096 | 4,639 ns | 4,747 ns | -1.4% | -13% to +14% |  |
| ready-read:16384 | 7,064 ns | 7,424 ns | -1.6% | -16% to +25% |  |
| ready-read:65536 | 15,095 ns | 18,174 ns | +0.1% | -7% to +43% |  |
| ready-read:262144 | 38,152 ns | 53,425 ns | +0.8% | -8% to +53% |  |
| ready-read:1048576 | 147,715 ns | 207,432 ns | -3.8% | -8% to +50% |  |

#### deno

7 rounds, load average 4–13.

| case | base | simd128 | change | rounds' range | every round |
|---|---:|---:|---:|---:|---|
| compile | 26.7 ms | 27.5 ms | +5.1% | -3% to +3585% |  |
| instantiate | 7.74 ms | 7.72 ms | +0.3% | -9% to +45% |  |
| codec first | 34.1 ms | 34.9 ms | -0.2% | -15% to +53% |  |
| codec warm | 1.09 ms | 1.03 ms | -0.1% | -20% to +28% |  |
| call | 220 ns | 224 ns | +1.3% | -0% to +6% |  |
| getter | 225 ns | 228 ns | +1.9% | -1% to +3% |  |
| record | 1,024 ns | 1,012 ns | +2.4% | -8% to +11% |  |
| object | 733 ns | 739 ns | +1.0% | -1% to +17% |  |
| stamped | 1,650 ns | 1,634 ns | +1.2% | -6% to +6% |  |
| write | 618 ns | 618 ns | +1.1% | -4% to +6% |  |
| ready | 4,326 ns | 4,364 ns | +1.1% | -9% to +7% |  |
| woken | 7,489 ns | 7,584 ns | +2.5% | -13% to +5% |  |
| loop | 7,849 ns | 7,942 ns | +0.8% | -16% to +6% |  |
| mbps:100 | 24.2 MB/s | 24.9 MB/s | +3.3% | -18% to +12% |  |
| mbps:1024 | 211 MB/s | 158 MB/s | -20.8% | -32% to +19% |  |
| mbps:16384 | 1,087 MB/s | 1,422 MB/s | +54.7% | -30% to +75% |  |
| mbps:65536 | 1,294 MB/s | 1,587 MB/s | +26.2% | -16% to +79% |  |
| mbps:1048576 | 3,056 MB/s | 3,165 MB/s | +4.6% | -4% to +20% |  |
| payload-byte | 2.14 ns | 2.13 ns | -0.6% | -5% to +3% |  |
| ready-read:16 | 4,584 ns | 4,698 ns | +4.1% | -6% to +15% |  |
| ready-read:64 | 4,604 ns | 4,797 ns | +4.9% | -10% to +23% |  |
| ready-read:100 | 4,953 ns | 4,853 ns | +3.4% | -12% to +17% |  |
| ready-read:256 | 4,969 ns | 5,156 ns | +5.1% | -8% to +21% |  |
| ready-read:1024 | 5,528 ns | 5,909 ns | +6.9% | -7% to +14% |  |
| ready-read:4096 | 6,302 ns | 6,608 ns | +3.9% | -7% to +12% |  |
| ready-read:16384 | 8,049 ns | 8,219 ns | +4.6% | -9% to +18% |  |
| ready-read:65536 | 10,457 ns | 10,516 ns | +3.5% | -15% to +34% |  |
| ready-read:262144 | 23,102 ns | 22,434 ns | -3.1% | -11% to +48% |  |
| ready-read:1048576 | 92,476 ns | 93,210 ns | +0.2% | -10% to +25% |  |

#### bun

7 rounds, load average 3–10.

| case | base | simd128 | change | rounds' range | every round |
|---|---:|---:|---:|---:|---|
| compile | 39.6 ms | 38.6 ms | -2.9% | -6% to +2% |  |
| instantiate | 11.6 ms | 11.7 ms | -2.3% | -16% to +4% |  |
| codec first | 17.6 ms | 17.8 ms | -1.8% | -10% to +4% |  |
| codec warm | 0.741 ms | 0.708 ms | -4.5% | -10% to +10% |  |
| call | 120 ns | 116 ns | -3.1% | -11% to +4% |  |
| getter | 132 ns | 133 ns | -1.3% | -11% to +6% |  |
| record | 206 ns | 199 ns | -4.5% | -9% to +8% |  |
| object | 571 ns | 545 ns | -3.3% | -11% to +14% |  |
| stamped | 850 ns | 925 ns | +9.3% | -16% to +19% |  |
| write | 498 ns | 516 ns | +2.4% | -21% to +13% |  |
| ready | 1,463 ns | 1,426 ns | -2.0% | -19% to +4% |  |
| woken | 3,290 ns | 3,291 ns | -1.8% | -10% to +15% |  |
| loop | 3,561 ns | 3,627 ns | -0.8% | -6% to +15% |  |
| mbps:100 | 75.0 MB/s | 73.9 MB/s | -1.5% | -5% to +13% |  |
| mbps:1024 | 551 MB/s | 512 MB/s | -9.1% | -22% to +8% |  |
| mbps:16384 | 1,410 MB/s | 1,426 MB/s | +0.5% | -1% to +13% |  |
| mbps:65536 | 1,640 MB/s | 1,648 MB/s | +0.1% | -1% to +6% |  |
| mbps:1048576 | 1,526 MB/s | 1,714 MB/s | +12.2% | -0% to +19% |  |
| payload-byte | 0.584 ns | 0.581 ns | -1.4% | -28% to +24% |  |
| ready-read:16 | 1,330 ns | 1,387 ns | +4.2% | -18% to +12% |  |
| ready-read:64 | 1,324 ns | 1,372 ns | +3.8% | -11% to +15% |  |
| ready-read:100 | 1,374 ns | 1,392 ns | +0.7% | -2% to +15% |  |
| ready-read:256 | 1,475 ns | 1,489 ns | -1.4% | -7% to +11% |  |
| ready-read:1024 | 1,914 ns | 1,961 ns | +3.7% | -6% to +7% |  |
| ready-read:4096 | 3,426 ns | 3,503 ns | +2.5% | +1% to +6% | slower |
| ready-read:16384 | 7,920 ns | 8,017 ns | +0.8% | -10% to +6% |  |
| ready-read:65536 | 24,839 ns | 25,308 ns | +1.9% | -12% to +6% |  |
| ready-read:262144 | 91,554 ns | 96,277 ns | +5.2% | -2% to +13% |  |
| ready-read:1048576 | 401,095 ns | 404,659 ns | +2.8% | -23% to +8% |  |

#### chromium

7 rounds, load average 4–23.

| case | base | simd128 | change | rounds' range | every round |
|---|---:|---:|---:|---:|---|
| compile | 19.0 ms | 18.7 ms | -1.2% | -9% to +7% |  |
| instantiate | 7.20 ms | 7.01 ms | -1.5% | -33% to +13% |  |
| codec first | 30.8 ms | 30.9 ms | +1.4% | -37% to +5% |  |
| codec warm | 0.865 ms | 0.883 ms | +1.4% | -2% to +3% |  |
| call | 306 ns | 307 ns | +1.2% | -1% to +11% |  |
| getter | 310 ns | 312 ns | +1.6% | -2% to +15% |  |
| record | 370 ns | 368 ns | +0.5% | -2% to +4% |  |
| object | 973 ns | 952 ns | -1.8% | -5% to +3% |  |
| stamped | 1,119 ns | 1,145 ns | +1.5% | -4% to +14% |  |
| write | 695 ns | 741 ns | +6.4% | +0% to +13% | slower |
| ready | 2,530 ns | 2,661 ns | +3.6% | -1% to +35% |  |
| woken | 7,587 ns | 8,026 ns | +5.8% | -0% to +17% |  |
| loop | 7,894 ns | 8,176 ns | +4.6% | -2% to +10% |  |
| mbps:100 | 38.8 MB/s | 37.5 MB/s | -3.7% | -10% to +2% |  |
| mbps:1024 | 290 MB/s | 278 MB/s | -3.6% | -13% to +2% |  |
| mbps:16384 | 710 MB/s | 682 MB/s | -6.1% | -28% to +9% |  |
| mbps:65536 | 1,012 MB/s | 946 MB/s | -0.3% | -24% to +15% |  |
| mbps:1048576 | 1,590 MB/s | 1,482 MB/s | -4.1% | -17% to +2% |  |
| payload-byte | 1.29 ns | 1.30 ns | +0.8% | -2% to +17% |  |
| ready-read:16 | 2,297 ns | 2,310 ns | +2.0% | -0% to +7% |  |
| ready-read:64 | 2,276 ns | 2,315 ns | +1.9% | -1% to +9% |  |
| ready-read:100 | 2,905 ns | 3,014 ns | +2.1% | -0% to +7% |  |
| ready-read:256 | 2,989 ns | 3,059 ns | +1.7% | -4% to +7% |  |
| ready-read:1024 | 3,621 ns | 3,690 ns | +2.3% | -8% to +14% |  |
| ready-read:4096 | 7,582 ns | 7,457 ns | +1.2% | -18% to +17% |  |
| ready-read:16384 | 17,051 ns | 17,536 ns | +3.1% | -39% to +35% |  |
| ready-read:65536 | 46,323 ns | 46,665 ns | +0.5% | -21% to +16% |  |
| ready-read:262144 | 131,204 ns | 129,138 ns | -0.9% | -17% to +8% |  |
| ready-read:1048576 | 475,928 ns | 476,421 ns | -1.5% | -11% to +10% |  |

#### firefox

7 rounds, load average 4–15.

| case | base | simd128 | change | rounds' range | every round |
|---|---:|---:|---:|---:|---|
| compile | 116 ms | 115 ms | -2.5% | -8% to +4% |  |
| instantiate | 6.06 ms | 6.10 ms | +0.0% | -9% to +9% |  |
| codec first | 3.72 ms | 3.52 ms | -4.3% | -15% to +3% |  |
| codec warm | 0.940 ms | 0.920 ms | -0.0% | -10% to +8% |  |
| call | 301 ns | 290 ns | -2.7% | -4% to +1% |  |
| getter | 303 ns | 299 ns | -1.6% | -4% to +1% |  |
| record | 392 ns | 386 ns | -1.3% | -3% to +2% |  |
| object | 957 ns | 950 ns | -0.2% | -4% to +1% |  |
| stamped | 1,235 ns | 1,243 ns | +0.6% | -4% to +6% |  |
| write | 819 ns | 826 ns | +1.0% | -10% to +8% |  |
| ready | 3,104 ns | 3,054 ns | -2.4% | -6% to +2% |  |
| woken | 8,070 ns | 8,049 ns | -0.1% | -3% to +7% |  |
| loop | 8,761 ns | 8,907 ns | +2.5% | -5% to +7% |  |
| mbps:100 | 32.1 MB/s | 32.1 MB/s | +0.9% | -5% to +52% |  |
| mbps:1024 | 303 MB/s | 313 MB/s | +4.4% | -9% to +49% |  |
| mbps:16384 | 1,721 MB/s | 1,883 MB/s | +4.9% | -28% to +56% |  |
| mbps:65536 | 2,789 MB/s | 2,947 MB/s | +0.9% | -27% to +106% |  |
| mbps:1048576 | 1,521 MB/s | 1,523 MB/s | +0.7% | -3% to +61% |  |
| payload-byte | 2.10 ns | 2.10 ns | +0.0% | -15% to +1% |  |
| ready-read:16 | 2,876 ns | 2,899 ns | -0.5% | -10% to +2% |  |
| ready-read:64 | 2,845 ns | 2,842 ns | -0.6% | -2% to +2% |  |
| ready-read:100 | 3,352 ns | 3,328 ns | -0.9% | -2% to +4% |  |
| ready-read:256 | 3,412 ns | 3,307 ns | +0.5% | -5% to +5% |  |
| ready-read:1024 | 3,483 ns | 3,414 ns | -0.0% | -8% to +5% |  |
| ready-read:4096 | 4,157 ns | 4,138 ns | +1.2% | -4% to +4% |  |
| ready-read:16384 | 7,958 ns | 8,709 ns | +6.0% | -20% to +39% |  |
| ready-read:65536 | 17,134 ns | 17,550 ns | +1.9% | -11% to +7% |  |
| ready-read:262144 | 46,182 ns | 46,084 ns | +0.3% | -15% to +9% |  |
| ready-read:1048576 | 516,133 ns | 528,555 ns | +1.9% | -7% to +5% |  |

#### webkit

7 rounds, load average 3–9.

| case | base | simd128 | change | rounds' range | every round |
|---|---:|---:|---:|---:|---|
| compile | 43.8 ms | 43.5 ms | -0.7% | -4% to +4% |  |
| instantiate | 9.36 ms | 9.66 ms | +3.2% | -89% to +15% |  |
| codec first | 16.4 ms | 17.0 ms | +2.3% | -60% to +11% |  |
| codec warm | 0.840 ms | 0.820 ms | -5.7% | -13% to +8% |  |
| call | 194 ns | 188 ns | -1.6% | -4% to +26% |  |
| getter | 208 ns | 203 ns | -1.7% | -14% to +18% |  |
| record | 274 ns | 271 ns | -1.8% | -6% to +48% |  |
| object | 786 ns | 780 ns | -0.8% | -20% to +32% |  |
| stamped | 1,033 ns | 1,013 ns | -2.3% | -41% to +34% |  |
| write | 697 ns | 669 ns | +1.3% | -34% to +9% |  |
| ready | 1,830 ns | 1,853 ns | +2.8% | -29% to +17% |  |
| woken | 4,182 ns | 4,110 ns | -2.8% | -12% to +44% |  |
| loop | 4,509 ns | 4,312 ns | -4.0% | -15% to +19% |  |
| mbps:100 | 52.6 MB/s | 55.4 MB/s | -0.2% | -8% to +23% |  |
| mbps:1024 | 407 MB/s | 404 MB/s | -1.4% | -7% to +13% |  |
| mbps:16384 | 1,340 MB/s | 1,358 MB/s | +0.5% | -4% to +8% |  |
| mbps:65536 | 1,612 MB/s | 1,605 MB/s | -1.5% | -6% to +3% |  |
| mbps:1048576 | 1,686 MB/s | 1,679 MB/s | -1.1% | -19% to +6% |  |
| payload-byte | 6.76 ns | 6.78 ns | +0.9% | -3% to +1% |  |
| ready-read:16 | 2,001 ns | 1,962 ns | +2.1% | -14% to +22% |  |
| ready-read:64 | 2,005 ns | 1,913 ns | -1.0% | -14% to +18% |  |
| ready-read:100 | 1,937 ns | 1,940 ns | +0.7% | -6% to +20% |  |
| ready-read:256 | 1,982 ns | 1,961 ns | +2.0% | -16% to +5% |  |
| ready-read:1024 | 2,631 ns | 2,648 ns | +0.1% | -5% to +2% |  |
| ready-read:4096 | 4,014 ns | 4,046 ns | +0.6% | -8% to +3% |  |
| ready-read:16384 | 9,413 ns | 9,330 ns | +0.5% | -11% to +4% |  |
| ready-read:65536 | 29,100 ns | 29,697 ns | +2.1% | -1% to +4% |  |
| ready-read:262144 | 104,458 ns | 106,699 ns | +0.7% | -4% to +14% |  |
| ready-read:1048576 | 431,426 ns | 437,598 ns | -0.2% | -9% to +9% |  |
