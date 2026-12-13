# [M] The api fixture's MSVC static library rebuilds to the same bytes

## Goal

Reproduce, root-cause, and fix the intermittent difference between two builds of the api fixture's `x86_64-pc-windows-msvc` static library, so the nightly `Binding packages / api fixture / build (windows, ...)` job's rebuild check passes every run. Non-goals: leaving `api.lib` out of the comparison, or a retry.

## Plan

Found by the 2026-12-11 triage of the scheduled Nightly. Run [48667211300](https://github.com/kixel-ai/rust2/actions/runs/48667211300) (2026-12-10, `ee5f8abb`) failed `package.py same`:

```text
a rebuild made other bytes:
c/api-fixture-0.0.0-x86_64-pc-windows-msvc.zip
  api-fixture-0.0.0-x86_64-pc-windows-msvc/lib/api.lib: ('73d646774ca3fe54...', (2026, 12, 10, 21, 12, 26), 2175008768) against ('2a67c7f692a6963c...', (2026, 12, 10, 21, 12, 26), 2175008768)
```

- Only `api.lib` differed: the archive's other members, the `x86_64-pc-windows-gnu` build, and every other target's packages matched.
- The same job passed on 2026-12-05 through 2026-12-09 and on 2026-12-11, so the difference is intermittent, and one sample does not say how often.

The ZIP diagnostic now reports differing COFF members, including long names. The original run's staged API files are available with `gh run download 48667211300 -p "api-fixture-api-*"`. Use that run's checkout with them: the fixture has changed since, and its runtime was then under `ffi/runtime/std`.

Remaining steps:

- On a Windows MSVC host, repeat the job's two builds (`bindings.yml`'s `build` job with `reproduce: true`: the second from a copy of the source one directory deeper) until `api.lib` differs, keeping both.
- Compare the two archives member by member and section by section (`llvm-ar`, `llvm-objdump`, `dumpbin`) to name what differs: a member's order, a timestamp or path the linker or `rustc` embeds, or codegen that depends on scheduling.
- Fix that source (as the build already does for paths with its remaps).
- Validate by repeating the two builds as many times as the reproduction took to show the difference, with none.

## Hosts

- windows - MSVC's linker and librarian write the archive.
