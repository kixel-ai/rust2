# Baseline Wasm SIMD for the web module

`rust2-ffi`'s web module builds for `wasm32-wasip1` with rustc's default features, which leave
out `simd128`. This measures moq's module built with `-Ctarget-feature=+simd128` against it:
size, instructions, and whether each engine runs it. [`simd128.sh`](simd128.sh) reruns it:

```bash
quest gate nix develop .#bench --command bench/ffi/simd128.sh .tmp/simd128
```

The flag goes in `CARGO_TARGET_WASM32_WASIP1_RUSTFLAGS`, which reaches both the exporter's
check of the module and the module's build, but not the exporter's own host build. The
exporter's proof records the target's features as the check saw them (`TARGET_FEATURE` in the
export's `build.rs`), so a build with a feature the check lacked, or lacking one it had, is
unproven, and the script fails unless the proof records `simd128`.

## Results

Measured 2026-12-12 at rust2 `6e24c7386` and the default moq pin, on an AMD Ryzen 9 9950X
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

Wall times are not reported: on this shared host three rounds of the same module moved by up
to ±40%, in opposite directions on different engines, so they could not resolve a change this
small.

### Engines

Each variant ran every case of [`export.ts`](/ffi/moq/bench/export.ts) once on Node 24.22,
Deno 2.9, Bun 1.4 (JavaScriptCore), Chromium 158, Firefox 160, and WebKit (Playwright's WPE
build, standing in for Safari), all of which compile and run the `simd128` module.
