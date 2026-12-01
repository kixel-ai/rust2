# [M] Alert before a binding package nears its registry's cap

## Goal

The nightly fails, naming the package and its share of the cap, when any binding package passes 90% of its registry's limit (`SIZE_LIMITS` in `ffi/release/package.py`), so a package is split or trimmed before a publish is refused. Every other caller of the size reports (the manual Check run and consumers' release builds through `bindings.yml`) keeps failing only over the cap itself. The Go module, whose files unpack to 452.72 MiB of Go's 500 MiB (90.5%, in nightly [46549831559](https://github.com/kixel-ai/rust2/actions/runs/46549831559)), drops well under the threshold.

## Plan

Decided 2026-12-01 (maintainer, /quest-run): ✅ keep this follow-up of [kixel-ai/rust2#1148](https://github.com/kixel-ai/rust2/pull/1148): a nightly alert at about 90% of each registry's cap, plus a fix for the Go module's size (rejected: a README note only).

- `report_sizes` takes the threshold, and the nightly passes it to all three commands that call it (`sizes`, `go`, and `web`), so a package past 90% fails the nightly's job after its table, while other runs fail only over the cap. Report each package's share of the cap in the table.
- Go: `ffi/release/README.md`'s Go step already plans the split, each platform's library in a module of its own whose one package's `#cgo` line links it, imported under that platform's build constraint. That keeps each module's zip under the cap, but does not limit downloads to one platform: `go get` and `go mod tidy` resolve imports across every build constraint ([mod_get_tags](https://go.googlesource.com/go/+/refs/tags/go1.27.3/src/cmd/go/testdata/script/mod_get_tags.txt)), so correct the README's claim that it does. Land the split with the alert (or first), since the Go module already passes 90% and would fail the first nightly. Go stays on the single `all` archive per platform that [moq-packages](/quest/m1/ffi-rs/moq-packages.md) gives static targets, which every per-crate Go package shares.
- Re-measure every package in a nightly and update [package sizes](/bench/ffi/README.md#package-sizes).

The archived nightly's packages also put JSR at 92.67% of its cap. The
[package sizes replay](/bench/ffi/README.md#package-sizes) confirmed the Go split
and the JSR alert. Run the updated nightly after settling whether to trim JSR
before rollout.

## Related

- [Split moq's bindings per crate](/quest/m1/ffi-rs/moq-packages.md) - its media crates grow every package, and its variants change the Go module layout
