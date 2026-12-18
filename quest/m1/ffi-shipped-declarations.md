# [M] Check the declarations shipped in Web and @rust2/std npm packages

## Goal

CI catches missing or changed public declarations and broken type entry points in installed Web and `@rust2/std` npm packages, including exports the example programs never use. Keep the strict TypeScript source checks and their snapshots unchanged.

## Plan

The surface check emits declarations with strict `tsc` across the rendered `.ts` modules, while npm ships a different set that `ffi/js/src/javascript.rs` generates one module at a time with oxc. Verify the installed Web and `@rust2/std` packages directly in `api_web_package`, without building an interim Node `npm pack`/`install` or `tsc`-over-`node/*.ts` baseline that the native Node-API rewrite will replace.

- Reuse `api_web_package` in `ffi/tests/fixtures.rs`, which already packs and offline-installs the Web binding and `@rust2/std` into one consumer. Keep the existing Web transcript and source checks intact.
- Split the verifier into two composable layers so native Node can reuse package verification without `.ts` wrapper sources:
  - **Installed-package verifier:** check that `package.json` `exports` lists `types` before `default`, resolve every explicit `types` target directly without fallback to `default` (TypeScript can fall through to `default` and find an adjacent `.d.ts` even when the explicit `types` path is broken), verify the exact shipped `.d.ts` set for both the binding package and `@rust2/std` (excluding raw assets such as `.wasm` or `.node`), and run strict `NodeNext` `tsc --noEmit` with `skipLibCheck: false` importing the root and every typed `./*` subpath by name. Report the package, entry point, and broken path or missing/extra declaration.
  - **AST-based declaration comparator:** compare each installed `.d.ts` file against strict `tsc` declaration output emitted from the same `.ts` sources (deriving the expected module set from that strict `tsc` output so a missing file cannot shrink the check). Canonicalize only documented, unit-tested equivalences — comments, formatting, relative `.ts` -> `.js` specifiers for the same module, and JSDoc-only `*$ ` namespace imports — using a parser + printer rather than lossy `typeToString` or ad-hoc regexes. Preserve type-only exports, aliases, signatures, re-exports, and module identity in both directions, reporting the package, entry point, and differing declaration.
- Keep negative mutation checks on copies of the already-installed Web consumer (avoiding repeated `npm pack`/`install` or fixture rebuilds): independently remove a public re-export, change a return type without renaming the function, and break the root and wildcard `types` paths one at a time with JavaScript intact. Add an equivalent negative check mutating `@rust2/std`'s root `types` target and shipped declaration. Each mutation must fail the package check independently while strict source checks still pass.

## Closes

- [#1990](https://github.com/kixel-ai/rust2/issues/1990)

## Related

- [Rust surface checks](https://github.com/kixel-ai/rust2/pull/1967) - follow the port to reuse its strict declaration emitter when available. The existing source check already supplies the reference behavior.
- [Native Node-API binding](/quest/m1/node-native-api.md) - reuses the shared installed-package verifier in `api_node_package` once native Node emits its real `.d.ts` and `package.json` layout.
