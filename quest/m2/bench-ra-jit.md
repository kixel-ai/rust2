# [S] Fold the build benchmark's ra-jit variant into Blaze

## Goal

The [build benchmark](/bench/build/README.md) measures Blaze under its current name only.
The `ra-jit` and `ra-jit-baseline` variants, and the ra-jit flake input that compiles
Blaze's pre-rename commit `d4f6027` from source, are gone. The numbers they recorded stay
in the README as history, labeled as Blaze before its 2026-10-24 rename.

## Plan

ra-jit is Blaze's name until 2026-10-24 (Blaze's README). The variant pins `d4f6027`, so
the benchmark and [warm-edit](/quest/m2/warm-edit.md) read as if they compared two tools.
Decided 2026-11-29 (maintainer, /quest-run): ✅ drop the variant and keep its results as
Blaze history (rejected: keep it as a second tool).

- Remove the variants from `bench/build/corpus.toml`, `run.sh`, `report.jq` and
  `.github/workflows/bench.yml`, and the input from `flake.nix` and `flake.lock`.
- Rewrite `bench/build/README.md`'s ra-jit sections as Blaze `d4f6027` history, keeping the
  measured results and the bugs seen on moq.
- Update `quest/m4/README.md`'s mention.
- Adding current Blaze as a variant stays with [warm-edit](/quest/m2/warm-edit.md), since
  no release builds moq-relay yet.
