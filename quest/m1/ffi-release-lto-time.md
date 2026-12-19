# [M] Measure and trim fat-LTO build time in the binding package matrix

## Goal

Measure the real `default` and `all` fat-LTO builds on the `bindings.yml` wheel hosts (`apple-darwin` and `windows`) and ship any worthwhile structural cuts needed for both jobs to fit safely inside the 120-minute timeout.

Non-goal: disabling LTO on shipped release libraries without measuring size and speed trade-offs first.

## Plan

[The timing study](https://github.com/kixel-ai/rust2/pull/1243) records per-crate timings for the six builds on each wheel host, the original package matrix wall times, and the [paired crate-type benchmark](https://github.com/kixel-ai/rust2/actions/runs/46945356654). The existing target directory reuses dependencies across the Python wheel, C and JVM. Releases no longer build the `abi3t` wheel or run the sdist consumer jobs, and Dart is gone too, so the study's six builds per wheel host are now four (Python, C, JVM, and the platform's static library) and the estimates below need re-measuring. Apple Swift/Go builds at a different deployment floor with line tables, and Windows Go builds for GNU instead of MSVC.

The Dec 3 nightly's single-variant jobs took 88m45s on Apple and 84m33s on Windows. Outside `Build` they took 6m49s and 8m52s. The 61 stand-in jobs used 12h15m52s of runner time, and 2h19m03s elapsed from the first job's start to the Intel macOS Python sdist consumer's finish. [Apple job](https://github.com/kixel-ai/rust2/actions/runs/47059021574/job/144094710196) · [Windows job](https://github.com/kixel-ai/rust2/actions/runs/47059021574/job/144094710312) · [Last consumer](https://github.com/kixel-ai/rust2/actions/runs/47059021574/job/144148473485)

In the paired benchmark's original-request arm, the four Cargo invocations after the first wheel in the shared target directory each reused 333 to 339 units and rebuilt three to six. The separate Apple Swift/Go and Windows GNU Go Cargo invocations took 17m08s and 14m33s. With the nightly's time outside `Build` added to the study's two-variant estimate, moving just those static invocations to separate jobs would put the remaining Apple job at roughly 114m and Windows at 134m. The estimate adds the stand-in's measured dynamic glue time once to represent a second variant. It omits extra dependencies, packaging, and any separate job's setup or queue time. Cargo measures the full glue compilation, including LTO and linking. [Paired benchmark reports](https://github.com/kixel-ai/rust2/actions/runs/46945356654#artifacts)

A self-profile of the moq stand-in's release glue crate on the shared x86_64 Linux host, rebuilt alone after its dependencies, took 367 s wall and 340 CPU s. It spent 76 s optimizing its own codegen unit, then 108 s optimizing and 133 s generating the merged fat-LTO module, each on one thread. With 16 codegen units in the glue it took 397 s wall and 351 CPU s, as fat LTO still optimizes and generates one merged module, and `libmoq.a` grew from 87.5 to 91.6 MB. Cutting this floor means changing what the glue exports or the shipped profile, which needs the size and speed measurements above. This also bounds the time from a Rust edit to a release C caller, which [generation-time](https://github.com/kixel-ai/rust2/pull/1305) handed here. [Release glue profile](/bench/generation/README.md#incremental-checks-under-mbx-and-the-release-glue)

When `main` can build both dynamic variants, compare both whole wheel-host jobs with the 120-minute cap, including packaging and setup. Use the per-crate reports to choose cuts if needed. Compare total runner time and elapsed time to the last required consumer separately, and preserve the byte-for-byte rebuild check. [Maintainer decision](https://github.com/kixel-ai/rust2/pull/1306#issuecomment-7395298128)

Decided 2026-12-12 (maintainer, `/quest-plan` in `rust2`): ✅ widen this benchmark to measure two structural LTO cuts alongside job splitting:
- **`lto = "thin"` (with ThinLTO cache) vs fat LTO:** benchmark build CPU, wall time, shipped binary size, and microbenchmark/frame-delivery throughput on `moq`'s release glue across Linux, macOS, and Windows to see whether `lto = "thin"` eliminates the 367 s single-threaded fat-LTO floor with negligible size/speed trade-off.
- **Shared-core LTO across per-language shims:** measure compiling and LTO-optimizing the core Rust library once (as a shared LTO-optimized static core / object) and linking the thin per-language shims (Python, C, JVM, static) against it rather than re-running full-crate LTO four times per host.

Decided 2026-12-17 (afk, /quest-afk): Measure the mixed baseline, ordinary ThinLTO and independent job splits first on a feature-split copy of the pinned stand-in, claiming cache savings only from observed reuse. Whether to still measure the 2026-12-12 shared-core LTO arm is held for the maintainer under `## Waiting`.

Decided 2026-12-17 (afk, /quest-afk): Keep the mixed profile and layout. The [two-variant measurements](/bench/ffi/release-lto.md) put the two hosted jobs at 86m46s and 99m51s. Thin grew all measured native wheels and JVM libraries. Independent Linux mixed builds matched across 22 files. The [LF fix](https://github.com/kixel-ai/rust2/pull/1994) cleared the Windows contract mismatch. After Go packaging fits, repeat both matrices to measure complete runner totals and elapsed time through the last required consumer.

Decided 2026-12-19 (maintainer, `/quest-run`): ✅ defer the 2026-12-12 shared-core LTO arm until [Python](/quest/m1/ffi-boundary/python-direct-glue.md) and [Kotlin](/quest/m1/ffi-boundary/kotlin-direct-glue.md) direct glue land, then measure it against their glue boundaries; the mixed baseline already fits under the 120-minute cap (rejected: measure now against today's boundaries; drop the arm).

## Required

- [Fit the MoQ Go module under the 450 MiB unpacked size budget](/quest/m1/ffi-go-module-size.md) - unblocks all five Go consumers for full two-variant matrix runs
- [Python direct glue](/quest/m1/ffi-boundary/python-direct-glue.md) - sets the Python glue boundary the shared-core arm measures
- [Kotlin direct glue](/quest/m1/ffi-boundary/kotlin-direct-glue.md) - sets the JVM glue boundary the shared-core arm measures

## Related

- [MoQ package measurements](/bench/ffi/multi-package.md) - the `default` and `all` dynamic builds to measure

## Closes

- [#1203](https://github.com/kixel-ai/rust2/issues/1203)
