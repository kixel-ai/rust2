# [S] Build the api fixture's Windows static library reproducibly

## Goal

Binding packages' Windows build of the api fixture makes byte-identical `api.lib` archives
on every rebuild, so its Rebuild step never fails on main.

## Plan

Failed once in 14 Nightly runs, on 2026-12-01 at `c34b2116`
([job 142314142655](https://github.com/kixel-ai/rust2/actions/runs/46549831559/job/142314142655)),
and twice on `quest/m1/ffi-packaging/reproducible` dispatches of `check.yml` on 2026-11-19:

```
a rebuild made other bytes:
c/api-fixture-0.0.0-x86_64-pc-windows-msvc.zip
  api-fixture-0.0.0-x86_64-pc-windows-msvc/lib/api.lib: ('56e442f6...', ...) against ('dced4b00...', ...)
```

The zip entries' times and sizes match, so the archive's contents differ. Rebuild the
library several times on Windows until two differ, then diff the archives' members (`lib
/list`, `dumpbin /all`) to find what varies, such as a member's timestamp, a codegen unit's
order, or a path, and remove the source of variation in the build rather than normalizing
the output afterward.

Culprit: no single PR; the reproducibility check
(`.github/workflows/bindings.yml`, Rebuild) found a variation that was always there.

## Hosts

- windows - only MSVC's archive varies
