# Vango local build cache

`vangod` keeps a persistent local action cache. Build tools use the `vango-cache` library to commit successful results, query prior input observations, restore outputs, and share cold dependency builds.

## Run the daemon

From `vango/`, run `cargo install --path crates/vangod --locked`. Start a single-user daemon with `vangod serve`. On Linux the owner-only socket defaults to `$XDG_RUNTIME_DIR/vango.sock`. macOS also supports an owner-only socket under the account's fixed temporary directory, which a shell's own `$TMPDIR`, such as `nix develop`'s, does not move. Windows uses a local named pipe restricted to the current user. Use `--socket` to select another endpoint and `serve --directory` to select an empty directory or reopen an existing Vango store. On Windows the daemon creates the directory itself with a protected ACL granting only SYSTEM, Administrators, and its own account, and refuses to open a directory it did not create or whose ACL grants anyone else.

`vangod status` checks the daemon, and `vangod status --json` also reports its remote cache. `vangod stats --json` prints local hits, misses, remote hits, saved compile CPU nanoseconds, and damaged blobs since daemon startup. Producers report user plus system CPU time. A hit counts when the client finishes the lease and reports using it. A remote hit counts each action fetched from the remote cache. `vangod gc --retain-bytes 0` evicts all unpinned results. Without `--retain-bytes`, it collects to the `--max-bytes` budget and reclaims index space. The daemon also collects to that budget after commits.

## Remote cache

A daemon shares its cache through one remote, chosen with `serve --remote`. Each local scope maps to the remote namespace of the same name (`local`, `agent`, `public`, `private`, `release-public`, `release-private`); every `agent` UID on a host shares the remote `agent` namespace. A local miss looks the action up remotely, fetches only the blobs its scope lacks, checks each against its BLAKE3 digest, and commits it locally before serving it. A missing remote object is a miss. A commit stored locally queues an upload under its own namespace, which the remote accepts only if the daemon's credential grants that namespace's write. Uploads run on four background workers, so commands return at once. `vangod flush` waits until the queue drains, prints upload counts as JSON, and fails if any upload failed: run it before an ephemeral runner ends. A namespace the remote refuses is not retried until the daemon restarts, and the queue is not kept across restarts.

Restores share eight slots, separate from the upload workers. A transfer fails only once it moves no bytes for 10 seconds, however long it runs. One failed connection, or 750 ms without one, marks the remote unreachable: lookups miss at once and uploads fail until a background probe every 30 seconds reaches it again. A `429` or `503` reply marks it throttled for its `Retry-After`, one second by default: lookups miss and uploads wait. `vangod status --json` reports `healthy`, `throttled`, or `unreachable`.

### Hub

`vangod serve --hub ADDR` also serves the daemon's own store over HTTP/2 without TLS, for a private network such as a tailnet, so the hub host's builds and its peers share one copy of each blob. Bodies are LZ4 frames. Peers point `--remote http://ADDR` at it with `--remote-token FILE`, a file holding a bearer token that the daemon re-reads for each request.

Authenticate peers with `--hub-tokens FILE`, a JSON object mapping each token's BLAKE3 hex digest to its grants, as in `{"<digest>": {"read": ["public"], "write": ["public"]}}`, where writing implies reading. Hash a token with `printf %s "$TOKEN" | b3sum`. `--hub-oidc-owner OWNER`, repeatable, also accepts GitHub Actions OIDC tokens with audience `vango` from repositories that owner holds. Such a token reads its repository's visibility namespace (`public`, or `private` for private and internal repositories) and the matching release namespace, and writes the visibility namespace only from a `merge_group` run or a `push` to a protected branch. Pull requests and tags only read. Only bearer tokens write release namespaces.

A hub serves 32 connections of up to eight streams each, and 32 transfers at a time, each holding a few 64 KiB chunks, so it streams concurrent restores in tens of MiB. A hit pins its action and blobs under a lease that lapses 60 seconds after its last read, and each read holds the pin until it ends, so collection never removes a blob mid-restore. An upload sends each blob unless an existence check finds it in the same namespace already. A blob another namespace holds is still sent, so naming a digest never reveals or claims another namespace's blob, and the store keeps one copy.

### S3

`--remote s3://bucket/prefix` uses an S3-compatible bucket, such as AWS S3, Cloudflare R2, or Backblaze B2, for hosted CI runners. Set `AWS_ACCESS_KEY_ID`, `AWS_SECRET_ACCESS_KEY`, `AWS_REGION`, and optionally `AWS_SESSION_TOKEN` and `AWS_ENDPOINT_URL` (R2's or B2's endpoint, addressed path-style). The credential needs `s3:GetObject`, `s3:PutObject`, and `s3:ListBucket` on the namespaces it uses, since without `ListBucket` a missing object reads as denied. Objects are zstd-compressed and written once under `prefix/<namespace>/`: `ac/<key>` holds an action, `cas/<digest>` a blob, and `inputs/<invocation>/<stamp>-<key>` an observed input set. An upload checks each object with `HEAD` before its `PUT`, so recompiled identical outputs cost no upload, and writes the action last with `If-None-Match: *`. Lifecycle rules may expire objects; an expired one is a miss.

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
