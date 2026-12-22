# rust2

New Rust projects, each until it earns its own repository, as swole, crabx, and [kla](https://github.com/kixel-ai/kla) did. Most take Rust to other places.

- **TypeScript**: an own rustc driver that translates a [documented Rust subset](nightly/ts/README.md) to TypeScript, without WASM.
- **C, then any language**: an [exporter](ffi/README.md) that turns a crate's `pub` API into a C ABI and header with no attributes, sharing the TypeScript driver's front end, and generates bindings over it in [C++](ffi/README.md#c), [Kotlin](ffi/README.md#kotlin), [Python](ffi/README.md#python), [Swift](ffi/README.md#swift), [Go](ffi/README.md#go), [TypeScript for the web](ffi/README.md#typescript-web), and [Node-API](ffi/README.md#node). The flake's `ffi` package is the one to pin. Its [release builder](ffi/release/README.md) turns an export into checked packages across all binding registries, published by the crate's own workflow.
- **Purity**: [rust2-pure](nightly/driver/pure/README.md) checks public APIs or selected functions for panics and host calls, including I/O, clocks and OS randomness.
- **Compile-CPU lint**: [rust2-lite](nightly/driver/lite/README.md), on the drivers' front end, reports the patterns that multiply a crate's compile CPU, such as unboxed spawns and exported generics and futures, and optionally denies async code in a poll-first crate.
- **Releases**: [rust2-release](release/README.md) plans, bumps, and publishes a Rust workspace's next release from git history and crates.io, and runs a `release` branch's releases end to end, to replace release-plz.
- **Faster builds**: a reproducible [build-speed benchmark](bench/build/README.md) on moq, [`vango`](vango/README.md), which builds Cargo workspaces over stock `rustc` and a shared action cache, and [checked MIR library tests](vango/README.md#mir-library-tests).
- **Benchmarks**: [swole](https://github.com/kixel-ai/swole), which counts the [binding benchmark](bench/ffi/README.md)'s instructions, lives in its own repository; `just ffi bench` times it.

[rust2.kixel.me](https://rust2.kixel.me/) shows the bindings, and what MIR adds to them, at a glance. Its page is [`site/public`](site/public/index.html), which `just deploy-site` publishes.

Everything here is early; the [quest tree](quest/README.md) holds the plan.

## Development

```bash
nix develop   # or direnv allow
just ci       # just check, then just test, as the merge queue runs them
```

Use `nix develop .#release` or `nix develop .#ts` for one project.
`.#ffi` carries the exporter and all binding tools. Use a shell such as `.#ffi-python`
for one binding and run its tests with `just ffi test -- --exact api_python`.
`nix flake show` lists the language shells.
Run project commands from the repository root, such as `just ts test` or `just ffi check`.
`just xtask --help` lists the TS, release, Vango, driver and FFI recipes, including nightly checks and benchmarks.

Nix and rustup both use the root `rust-toolchain.toml` for the stable workspace,
including the `rust2-ffi` CLI and generators. `nightly/rust-toolchain.toml` pins the
compiler for the `rustc_private` crates in `nightly/`, including `rust2-extract`.
Cargo runs that helper as a compiler wrapper. It calls back into the stable CLI
and waits for generator diagnostics while rustc can still render them.
The flake follows Quest's nixpkgs pin so mbx can reuse Rust artifacts built with
the same C compiler across repositories. A Quest update that moves nixpkgs can
also rebuild language tools. Focused shells only fetch the ones they use.

## Benchmarks

Run `just xtask bench <build|ffi|generation|ts>` in the dev shell after `mbx setup`. For a short run on a shared host, use

```bash
nix develop --command quest gate just xtask bench build --variant baseline --runs 1
nix develop --command quest gate just xtask bench generation --rounds 1 --verify
nix develop .#bench --command quest gate just xtask bench ffi --smoke
nix develop .#bench --command quest gate just xtask bench ts --smoke
```

[Build](bench/build/README.md) also supports `build nix` for the Linux release comparison.
[Generation](bench/generation/README.md) checks each edit against native Rust.
[FFI](bench/ffi/README.md) smoke runs the Rust caller. [TS](nightly/ts/README.md) smoke runs
one codec family and all async depths on native Rust, Node and Bun. Omit `--smoke` on Linux
to include the full workloads and browsers. Smoke outputs use `target/bench-smoke` under
`ffi` and `nightly/ts` so they leave full reports intact.

Each suite keeps its raw results and writes `metrics.json` beside `report.md` in
[swole](https://github.com/kixel-ai/swole)'s `--out` format. One sample holds the reported
aggregates at `samples[0].metrics[case][measure].value`, with units in `units[measure]`.
Swole counts bracketed instructions. The suites still time external builds and native
runtimes pending [external timing support](https://github.com/kixel-ai/swole/issues/380).

## License

Licensed under either [MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE), at your option.
