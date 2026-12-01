# [XS] Run the debug CPython without the dev shell's sysconfig name

## Goal

Nightly's "Export to C under sanitizers and Miri" passes `api_python_debug` again: the debug
CPython the sanitize shell names reads its own `sysconfig`.

## Plan

Failing since 2026-11-23, every run
([job 142115466962](https://github.com/kixel-ai/rust2/actions/runs/46494457546/job/142115466962)):

```
File ".../ffi/tests/api.py", line 31, in <module>
  if sysconfig.get_config_var("Py_GIL_DISABLED"):
ModuleNotFoundError: No module named '_sysconfigdata__linux_aarch64-linux-gnu'. Did you mean: '_sysconfigdata_d_linux_aarch64-linux-gnu'?
```

The dev shell's CPython setup hook exports `_PYTHON_SYSCONFIGDATA_NAME` (and
`_PYTHON_HOST_PLATFORM`) for the shell's own release build, checked with `nix develop
--command env`. The debug build in `RUST2_PYTHON_DEBUG` has ABI flag `d`, so its data module
is `_sysconfigdata_d_*`, and the inherited name points it at one it lacks.
[#966](https://github.com/kixel-ai/rust2/pull/966) added the first `sysconfig` read to
`api.py`, which surfaced it. `python_checks`, which runs the debug and TSAN checks first,
already starts each interpreter through `sysconfig_free` (`ffi/tests/fixtures.rs`), which
removes both variables; only `api_python_debug`'s `api.py leaks` subprocess starts the debug
interpreter directly and inherits them.

The fix wraps that subprocess in `sysconfig_free` too, so `api.py` keeps its check. Reproduce and validate with
`nix develop .#sanitize --command just ffi sanitize` (it builds both CPythons from source).

Culprit: [#966](https://github.com/kixel-ai/rust2/pull/966) - read `sysconfig` from interpreters that inherit the shell's sysconfig name (found by check).
