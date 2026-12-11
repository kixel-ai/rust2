# Vango local build cache

`vangod` keeps a persistent local action cache. Build tools use the `vango-cache` library to commit successful results, query prior input observations, restore outputs, and share cold dependency builds. `vango-shim` puts stock Cargo builds on it.

## Run the daemon

From `vango/`, run `cargo install --path crates/vangod --locked`. Start a single-user daemon with `vangod serve`. On Linux the owner-only socket defaults to `$XDG_RUNTIME_DIR/vango.sock`. macOS also supports an owner-only socket under the account's fixed temporary directory, which a shell's own `$TMPDIR`, such as `nix develop`'s, does not move. Windows uses a local named pipe restricted to the current user. Use `--socket` to select another endpoint and `serve --directory` to select an empty directory or reopen an existing Vango store. On Windows the daemon creates the directory itself with a protected ACL granting only SYSTEM, Administrators, and its own account, and refuses to open a directory it did not create or whose ACL grants anyone else.

`vangod status` checks the daemon. `vangod stats --json` prints local hits, misses, remote hits, saved compile CPU nanoseconds, and damaged blobs since daemon startup. Producers report user plus system CPU time. A hit counts when the client finishes the lease and reports using it. The remote hit counter is reserved for remote cache integration. `vangod gc --retain-bytes 0` evicts all unpinned results. Without `--retain-bytes`, it collects to the `--max-bytes` budget and reclaims index space. The daemon also collects to that budget after commits.

## Build through vango-shim

`vango-shim` is Cargo's `RUSTC_WRAPPER`. Install it with `cargo install --path crates/vango-shim --locked` and set `RUSTC_WRAPPER=vango-shim`, or link it as `cargo` ahead of the real one on `PATH` so it sets the wrapper itself, keeping any wrapper already set. It uses the single-user daemon's socket when that exists, else the one `/run/vango` role socket the process may open, reading that role's namespaces in order and writing its own. When no daemon answers, it warns and compiles locally.

- **Key**: the compiler's identity (every program Cargo chained, `librustc_driver`, and the target's standard library, by content), the target, every rustc argument verbatim, and Cargo's, rustc's, clippy's, and the linker drivers' environment variables. Workspace, target, `CARGO_HOME`, and sysroot paths become tokens first, so other worktrees share results. No flag is stripped or refused.
- **Inputs**: the files rustc's dep-info names, `--extern` crates, bundled static libraries, the variables dep-info's `env-dep` lines name (by their raw value), and every file the linker read. A later compile rehashes the four most recent input sets in its own worktree before looking a result up. A result is kept only when every input predates the compile.
- **Linking**: the shim passes rustc `-C linker=` a trampoline named like the real linker, so rustc infers the same flavor, and runs the real one with its reporting flag: `--dependency-file` for lld, GNU ld, and mold (`-Wl,` through a C driver), `-dependency_info` for Apple ld64, and `--trace` for wasm-ld. gold and MSVC linkers report nothing, so those links build uncached.
- **Outputs**: the files rustc wrote for the crate in `--out-dir`, plus its stdout and stderr. Dep-info, stdout, and stderr are stored with path tokens and restored with this worktree's paths, so Cargo's freshness checks, artifact notices, and diagnostics name it. A failed compile is not stored.
- **Pass-through**: probes, `--print`, stdin, `-o`, and compiles without dep-info run uncached. So do workspace crates under a `RUSTC_WORKSPACE_WRAPPER` other than `clippy-driver`, since such a wrapper, as rust2's drivers do, can write files the shim cannot see.
- **Cold dependencies**: a crate under `CARGO_HOME` claims its pre-discovery key, so concurrent builds in other worktrees wait for one producer.

A crate whose `env!` or `option_env!` reads a worktree path, such as `OUT_DIR`, `CARGO_MANIFEST_DIR`, or `CARGO_BIN_EXE_*`, and every crate that depends on it, misses in another worktree, since the binary embeds that path. `bench/build/vango-shim.sh` measures the shim on this workspace.

## Linux shared hosts

Run `vangod --system serve` as the system service and configure the role sockets with repeated `--group ROLE=GID` flags. Each enabled role needs a distinct GID. Group membership and Nix sandbox socket mounts must match the slot's trust and visibility. Do not put a public sandbox identity in a private or trusted writer group. The daemon owns the cache directory and listens under `/run/vango`. Its owner-only `admin.sock` serves status, stats, and GC.

Mount a Nix slot's role socket into its builds at the same path, as in `extra-sandbox-paths = /run/vango/nix-public.sock`, with the role's GID set to the build users' group. A build's user namespace cannot name root, so Nix role clients authenticate the socket by where the supervisor mounted it: the socket and each directory above it must belong to root, or inside a user namespace to an unmapped owner, and no directory may let group or others replace its child. Other roles require the daemon to run as root.

| Role | Read | Write |
| --- | --- | --- |
| `agent` | Public, public release, own UID's agent cache | Own UID's agent cache |
| `nix-public` | Public, public release | |
| `nix-private` | Private, private release | |
| `ci-public` | Public, public release | Public |
| `ci-private` | Private, private release | Private |
| `release-public` | Public release | Public release |
| `release-private` | Private release | Private release |

A blob is available only as an output of an action authorized by the connected socket. Unix clients receive open read-only file descriptors. The Windows pipe admits only processes running as the daemon's account and sends them paths in its store, so Windows restores require the same account.

The daemon runs its own store work, such as resolving a key, opening an output, or committing an upload, on one pool of eight slots that every role shares, first come, first served. Nothing that waits on a client holds a slot: reading its request, streaming its upload, or its lease between reads. Each socket serves 32 connections at once and leaves later ones queued. Dedup claims park outside that cap, up to 256 per socket. A lease holds only its action's metadata, and an upload holds only a 64 KiB chunk buffer. Each socket has four buffer permits. A request over 16 KiB, a lookup, an input set, or an output read takes one before the daemon reads or fetches its data, and releases it once sent, so a slow or flooding client spends only its own role's buffers. Each socket that can write stages uploads in its own share of the cache size, counted as bytes arrive. Each message must arrive or leave whole within 30 seconds, and an upload must move 1 MiB every 30 seconds. A request that waits five seconds for a slot or for one of its socket's buffers, a commit larger than its socket's share or that fills it, and a claim past its socket's cap get `Error::Busy`: compile locally. A finished upload waits for its slot as long as the pool stays full, and its client waits for the outcome.

## Client behavior

- Compute the action key from the complete invocation and its inputs. Commit via `Client::commit`. Concurrent commits of the same key keep the first complete result.
- Store raw rustc JSON diagnostics as `Artifact::Diagnostics`. Use `DiagnosticPolicy::evaluate` for post-compile warning promotion. Native compiler flags that change results or exit status belong in the action key.
- Use `Client::claim` on a pre-discovery key for cold non-workspace dependencies. The elected producer publishes its observed inputs and result. A waiter supplies a function that rehashes each input in its own worktree. A missing or changed input means a local compile. A claim lapses ten minutes after election: its waiters compile locally, and a late producer's `publish` commits without the claim.
- A `Payload::File` output keeps its file's permission bits, and a `Payload::Bytes` output takes the mode it names. Restore files by logical output index to a caller-selected path. The client stages each output beside its destination, applies the producer's mode, and then atomically renames it. It prefers a reflink and otherwise copies. It hardlinks the CAS file only for a `Mode::READ_ONLY` output when the caller neither owns the file nor runs as root, so it cannot change the shared inode. Linux's `fs.protected_hardlinks` also refuses that link, so such restores copy. Windows restores ignore the mode.
- Call `CacheHit::finish` after consuming the outputs. Dropping the connection or leaving a lease idle for 30 seconds releases the pin. Read and restore helpers renew the lease while they work.

The SQLite WAL index roots the CAS in committed actions. Outputs under 128 KiB are part of the action record. Larger outputs use immutable BLAKE3 files, sealed `0444`. The daemon opens each blob without following links and checks the open file's type, exact mode, and size. A damaged blob makes the request fail with `Error::Corrupt`. It also invalidates every action using the blob in one transaction, so a later commit that repairs the blob revives none of them. Startup applies the same check to every referenced blob and removes abandoned uploads and unindexed files. A commit replaces any unindexed file at a blob's path with the copy it hashed. A commit streams file bytes and uses a bounded metadata message. Each invocation retains up to four recent input observations, each sent as a separate message.
