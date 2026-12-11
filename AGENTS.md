rust2 holds new Rust projects until each earns its own repository: [rust2-ffi](ffi/README.md) (configless `pub` API exporter across C, C++, Go, Kotlin, Python, Swift, Web WASM, and Node-API), [rust2-ts](ts/README.md) (safe-Rust-to-TypeScript rustc driver), [rust2-lite](driver/lite/README.md) (compile-CPU linter), [rust2-release](release/README.md) (Rust workspace releaser), [kla](kla/README.md) (exhaustive model checker for pure state machines), and build-speed tooling (`vango`, `mir-vm`, and [bench/build](bench/build/README.md)). Prebuilt CLI distribution moved to [kixel-ai/crabx](https://github.com/kixel-ai/crabx) and its benchmark runner moved to [kixel-ai/swole](https://github.com/kixel-ai/swole).
Each project lives in its own top-level directory; the [quest tree](quest/README.md) says what each is doing now.

# Required

- An unsupported construct or malformed input is a compile error with a source span, never a warning, a silent fallback, or a runtime failure. Generated code panics only where the Rust source does.
  A binding is the exception. It checks at run time only the Rust rules its language cannot express: borrow exclusivity, use after a move or close, the thread of a value that is not `Send`, and a call of an item the library's target lacks. A failed check raises the language's own error, or aborts where it has none; a Rust panic aborts.
- Generated output must match the source's semantics exactly: integer widths and overflow, drop order, laziness, and error paths. Prove it with differential tests against native Rust, not by inspection.
- Prioritize safety, exact semantics, and avoiding refusals first, performance second, and ergonomics third (callers are largely agents). Aim to support all safe Rust rather than refusing an awkward construct unless supporting it carries a massive performance penalty; take a faster representation (such as automatic copying for `Copy` types) only when equivalence is proven, while still refusing unsupported constructs and deliberate target limits with a source span.
- A binding's types are lossless: every value of the Rust type crosses and returns exactly. A native type stands in only where it matches Rust's semantics and converting it to the Rust type can never fail, such as `bool`, or a byte array for `Vec<u8>` in most languages. Otherwise use runtime wrapper types to express Rust types and behavior that other languages cannot express natively (such as `std.NonZero`, `Ref<T>`, or a checked `std.Str`), with explicit conversions or `.clone()` rather than implicit cloning (existing borrowed-return cloning in `ffi/README.md` stays until `quest/m1/ffi-refs/` replaces it). The caller checks a value once, at conversion, rather than in every call it passes through, and a value Rust cannot hold fails there, never in a call. The exception is an integer narrower than the language's own in Python and TypeScript, which a call checks rather than wrapping every integer.
- Everything is configless, with opinionated names and defaults. Translators take stock crates as they are: no annotations, and no config beyond true platform boundaries. Each config key or source change a consumer needs is a gap to close.
- A vanity rename, if ever supported, is opt-in and lives inline in source next to the item, never in a config file.
- `moq-dev/moq` is the first consumer of every project here (`kixel-ai/code` (private) also consumes `rust2-ffi` for `rs/kcode-client`); a binding target may be planned before any consumer asks for it.
- Nothing here has outside users yet, so breaking changes to APIs, ABIs, and packages are encouraged: change the thing in place rather than keeping a compatibility path, and batch breaks into the next release a maintainer cuts. A published version never changes, so break it with the next version, and a version bump a check requires goes in the breaking PR.

# Development

PRs target `main`.
Run `just ci` before every push: `nix develop --command quest gate just ci` where Nix is, and `mise exec -- quest gate just ci` on Windows (see `CONTRIBUTING.md`).
Exit 3 means every runnable check passed and the run refused only what this host can't run, which its last lines name and the merge queue runs: record those under the PR's `## Validation` and push, rather than retrying.

Quests: before any work, run `quest context` and follow it, unless this session already holds its rules.
