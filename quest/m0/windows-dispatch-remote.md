# [XS] Exercise the unreachable release remote on Windows

## Goal

Both unreachable-remote cases in `sh/dispatch.test.py` reach their fetch assertions on Windows and Linux. Keep coverage of both a held release ref and a missing one.

## Plan

The full Windows suite on [PR 1719](https://github.com/kixel-ai/rust2/pull/1719) failed both cases before dispatch ran. `shutil.rmtree(origin)` raised WinError 5 on read-only files under `objects/`. Point the fixture remote at a nonexistent local directory instead and let the temporary directory clean up the repository. Run the dispatch tests on both hosts.

## Hosts

- windows - reproduce the read-only Git object failure.
