# [L] Run Vango inside its own Linux sandbox

## Goal

On Linux, a test under strict `vango test` can build and test a fixture workspace with an inner Vango, `vango-shim` or `vangod`, and can run the toolchains rust2's tests need, without relaxing what the outer sandbox denies.

## Plan

Follow the [epic's rules](/quest/m1/vango/strict-tests/README.md).

Failures on aarch64 Linux on 2026-12-22: `vango` `build` 92 of 98, `splice` 9 of 9, `affected` 6 of 7 and `foreign` 3 of 5; `vango-shim` 52 of 57; `vango-exec` 11 of 65; `vango-cache` 18 of 81; `vangod` 9.

- **Nested mounts**: an inner Vango mounts its own `/vango` (`vango/crates/vango-cache/src/mounts.rs`). Inside the strict sandbox it can't: a nested user namespace starts, but `/proc/self/uid_map` is read-only, so every mount fails (tried on 2026-12-22). Landlock would refuse the mount next, since it blocks any mount change by a process it restricts. Without the sandbox, the inner mount hides the outer `/vango` that holds its executable and shared libraries. The private root below fixes this.
- **Nested tracing** is a separate problem, which the private root does not solve and its trial leaves out. A cached strict batch runs under a seccomp listener, and the kernel allows only one per process tree (`vango/crates/vango-cache/src/trace/seccomp.rs`). Tests that need an inner trace, such as `vango/crates/vango/tests/foreign.rs`, need the outer tracer to serve them, or to test the tracer's own logic without a second listener.
- **Daemon tests**: `vangod` and `vango-cache` tests get "Connection refused" or "No such file". Put their sockets in scratch and check peer credentials inside the user namespace.
- **Toolchains**: Bun and `swiftc` crash under the sandbox alone. Trace what each is denied and grant it for every test, only if its content is safe to put in the verdict key.
- **Time limits**: 60 s is firm. Make a slow nested build smaller, or share its fixture's dependencies. The ffi fixtures are [their own quest](/quest/m1/vango/strict-tests/ffi-fixtures.md).

### Private mount root

Decided 2026-12-22 (maintainer): ✅ replace Landlock with a hardened private mount root, starting with the trial below (rejected: an outer mount broker, where one path bug exposes the host; keeping Landlock without nesting, which leaves Vango's own mounts and sandbox untested).

✅ One accepted exposure: a test can read its own `/proc/self/*`, because an inner Vango must write `/proc/self/uid_map`. That includes `mountinfo`, which names host paths. Everything else denied today stays denied.

- **Root**: in `vango/crates/vango/src/harness/sandbox.rs`, `pivot_root` into a small `tmpfs` that holds read-only binds of what `filesystem()` grants today, then detach the old root. An inner namespace can't make those binds writable. Don't reuse `Mounts::build` unchanged: it mounts the whole checkout and target directory, while Landlock grants only the workspace, the test executable and its libraries.
- **`/proc`**: enter new PID and cgroup namespaces and mount a fresh `/proc`. Cover every top-level entry except `self`, `thread-self`, `meminfo` and the process entries with an empty mode-`0000` file or directory. An inner namespace can't remove those covers, and the kernel refuses it a fresh `/proc` (both tried on 2026-12-22), so an inner sandbox reuses the covered one. A small PID 1 forwards signals and reaps, since the kernel drops a signal PID 1 doesn't handle.
- **Other processes**: `/proc/1` and a child's entry are not the test's own `/proc/self`, and a plain fresh `/proc` lets a test read PID 1's environment (tried on 2026-12-22). Deny them.
- **`/vango` and scratch**: compiled paths stay at `/vango/...`, so cache keys do not change. An inner `/vango` hides the outer one, so keep what the inner run still needs elsewhere:
  - Bind the batch's scratch at a second fixed path outside `/vango`, and point `TMPDIR`, `TEMP`, `TMP` and `HOME` there. Don't use `/tmp`, where a write is denied today. Keep the `/vango/target/.../tmp` alias for the compiled `CARGO_TARGET_TMPDIR`, and have the tracer treat the new path as private scratch.
  - Copy the `__vango_test` helper and its libraries outside `/vango` when Vango itself runs from there, as `install_one` in `vango/crates/vango/src/link.rs` does for the linker trampoline.
- **Symlinks**: Ubuntu's `/usr/bin/cc` goes through `/etc/alternatives`. Recreate only the links the granted paths need, not the directories that hold them.

Without Landlock a test can mount and can read more of `/proc`, so the verdict cache needs two protections, and one allowance to keep its hits:

- **Mount calls make a verdict untraceable**: the tracer sees none of them today, so a test could bind a workspace file into scratch and read it unrecorded. Add `mount`, `umount2`, `pivot_root`, `move_mount`, `open_tree`, `open_tree_attr`, `fsmount` and `chroot` to `SYSCALLS` in `trace/seccomp.rs` as `Effect::Untraceable`. The sandbox's own mounts don't count, since recording starts when the helper executes the test, so PID 1 must not add an `execve`.
- **`process_local` narrows to an allowlist** in `vango/crates/vango-cache/src/trace.rs`. It exempts every path below `/proc/self`, at any depth, so today a fixture read through `/proc/self/cwd` already goes unrecorded. Exempt exactly `maps`, `exe`, `fd` and `fd/<n>` with nothing beneath them.
- **Keep ordinary verdicts cached**: Rust's `available_parallelism` reads `/proc/self/cgroup`, and once that succeeds it looks in `/sys/fs/cgroup`. Either would now disable caching for every test that calls it. In a cgroup v2 namespace the file always reads `0::/`, and the root has no `/sys`, so exempt that value and record a `/sys` lookup as absent.

**Trial first**, on a spike branch, on both Nix Linux and stock Ubuntu with its user namespace restriction lifted as `.github/workflows/nightly.yml` does. Run the outer Vango with `--no-cache` for the first three, so nested tracing plays no part:

1. `a_body_edit_splices_into_test_binaries` in `vango/crates/vango/tests/splice.rs`, without the `--no-sandbox` its helper adds.
2. `runner_pins_clock_and_randomness_and_refuses_sleep`, `runner_tracks_tls_bundles_without_exposing_siblings` and `runner_traces_child_fixtures_and_enumerated_environment` in `tests/build.rs`. A path missing from the root now fails with `NotFound`, so update their `PermissionDenied` checks.
3. A test that runs `cc` and reads the TLS certificates, for Ubuntu's symlinks.
4. With the cache on, ordinary tests: one that calls `available_parallelism` replays from cache. One that mounts, one that reads `/proc/self/mountinfo` and one that reads a fixture through `/proc/self/cwd` do not.

It passes when all of that holds on both systems, and a test, also from a nested user namespace with its own mounts, still can't reach `/etc/passwd`, `/proc/cpuinfo`, `/proc/sys/vm/overcommit_memory`, a host process, `/proc/1`, a sibling TLS bundle, a socket under the host's `/run`, or write outside its scratch. If it fails, or anything else denied today becomes reachable, stop and ask the maintainer.

### Proof

Prove the outer sandbox still holds: a test run through an inner Vango must fail to read a host file, write to the checkout or reach the network.

## Hosts

- linux - the sandbox is Linux only

