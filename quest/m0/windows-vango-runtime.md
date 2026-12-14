# [M] Fix Vango's Windows test failures outside the build suite

## Goal

Pass the Windows Vango tests outside `vango::build` with warnings denied. [The compilation fix](https://github.com/kixel-ai/rust2/pull/1783) exposed 15 runtime failures there with `mise exec -- quest gate just vango test --no-fail-fast`. [Library uplift](https://github.com/kixel-ai/rust2/pull/1727) covers the build fixture and tracks the build suite separately.

## Plan

- Compare the five metadata failures with Cargo's native registry and git paths and diagnostic separators. Use an absolute Windows path in the source replacement test.
- Trace why the abort test graph lacks build units and why the shim's compiler path and rustdoc JSON checks fail. Investigate the slow `another_worktree_hits_every_crate` run.
- Keep Linux ELF splicing disabled on Windows. Check the full rebuild behavior there and keep all six splice cases on eligible Linux hosts. Investigate the slow doctest case.

## Hosts

- windows
