# [M] Alert before a binding package nears its registry's cap

## Goal

The nightly fails, naming the package and its share of the cap, when any binding package passes 90% of its registry's limit (`SIZE_LIMITS` in `ffi/release/package.py`), so a package is split or trimmed before a publish is refused. The merge queue keeps failing only over the cap itself. The Go module, whose files unpack to 452.72 MiB of Go's 500 MiB (90.5%, in nightly [46549831559](https://github.com/kixel-ai/rust2/actions/runs/46549831559)), drops well under the threshold.

## Plan

Decided 2026-12-01 (maintainer, /quest-run): ✅ keep this follow-up of [kixel-ai/rust2#1148](https://github.com/kixel-ai/rust2/pull/1148): a nightly alert at about 90% of each registry's cap, plus a fix for the Go module's size (rejected: a README note only).

- `package.py sizes` takes the threshold from the run: the nightly passes it, so a package past 90% fails the nightly's job after its table, while the queue's run fails only over the cap. Report each package's share of the cap in the table.
- Go: `ffi/release/README.md`'s Go step already plans the split, each platform's library in a module of its own whose one package's `#cgo` line links it, imported under that platform's build constraint, so `go get` downloads only the platform it builds for. Land it with the alert (or first), since the Go module already passes 90% and would fail the first nightly. Check the split against [moq-packages](/quest/m1/ffi-rs/moq-packages.md)'s per-crate Go packages and `default`/`all` variants, which multiply the modules.
- Re-measure every package in a nightly and update [package sizes](/bench/ffi/README.md#package-sizes).

## Related

- [Split moq's bindings per crate](/quest/m1/ffi-rs/moq-packages.md) - its media crates grow every package, and its variants change the Go module layout
