# rust2

New Rust projects, each until it earns its own repository, as swole and crabx did. Most take Rust to other places.

- **TypeScript**: an own rustc driver that translates a [documented Rust subset](ts/README.md) to TypeScript, without WASM.
- **C, then any language**: an [exporter](ffi/README.md) that turns a crate's `pub` API into a C ABI and header with no attributes, sharing the TypeScript driver's front end, and generates bindings over it in [C++](ffi/README.md#c), [C# / Unity](ffi/README.md#c-1), [Kotlin](ffi/README.md#kotlin), [Python](ffi/README.md#python), [Swift](ffi/README.md#swift), [Go](ffi/README.md#go), [Dart](ffi/README.md#dart), [TypeScript for the web](ffi/README.md#typescript-web), [Node-API](ffi/README.md#node), and [React Native](ffi/README.md#react-native). The flake's `ffi` package is the one to pin. Its [release builder](ffi/release/README.md) turns an export into checked packages across all binding registries, published by the crate's own workflow.
- **Lean 4**: [rust2-lean](driver/lean/README.md), a spike on the drivers' front end, translates a pure Rust subset to Lean 4 for proofs.
- **Model checking**: [kla](kla/README.md), an exhaustive model checker for pure Rust state machines, which checks moq's safety and liveness properties, under fairness, on the Rust itself, to replace its TLA+ specs.
- **Public-visibility audit**: [rust2-pub](driver/pub/README.md), on the drivers' front end, finds the `pub` items no other crate needs and validates narrowing them.
- **Compile-CPU lint**: [rust2-lite](driver/lite/README.md), on the drivers' front end, reports the patterns that multiply a crate's compile CPU, such as unboxed spawns, exported generics and futures, and serde derives on exported types, and optionally denies async code in a poll-first crate.
- **Releases**: [rust2-release](release/README.md) plans, bumps, and publishes a Rust workspace's next release from git history and crates.io, and runs a `release` branch's releases end to end, to replace release-plz.
- **Faster builds**: a reproducible [build-speed benchmark](bench/build/README.md) on moq, plus planned Cargo-replacement and compile-CPU tooling (`vango`, `mir-vm`, and `rust-lite` in the [quest tree](quest/README.md)).
- **Benchmarks**: [swole](https://github.com/kixel-ai/swole), which counts the [binding benchmark](bench/ffi/README.md)'s instructions, lives in its own repository; `just ffi bench` times it.

Everything here is early; the [quest tree](quest/README.md) holds the plan.

## Development

```bash
nix develop   # or direnv allow
just ci       # just check, then just test, as the merge queue runs them
```

Use `nix develop .#kla`, `nix develop .#release`, or `nix develop .#ts` for one project.
`.#ffi` carries the exporter and all binding tools. Use a shell such as `.#ffi-python`
for one binding and run its tests with `just ffi test -- --exact api_python`.
`nix flake show` lists the language shells.
Put Just flags for a project after its name, as in `just ffi --list`.

`rust-toolchain-stable.toml` pins stable Rust for Nix. When bumping it, update
the rustup pins in `kla`, `release`, and `ffi/runtime/std` to match.
`rust2-std` ships its rustup pin, so updating it requires a crate version bump.
The flake follows Quest's nixpkgs pin so mbx can reuse Rust artifacts built with
the same C compiler across repositories. A Quest update that moves nixpkgs can
also rebuild language tools. Focused shells only fetch the ones they use.

## License

Licensed under either [MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE), at your option.
