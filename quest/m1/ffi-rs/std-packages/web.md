# [L] @rust2/std for the web, Node, and React Native

## Goal

npm `@rust2/std` holds `ffi/runtime/rt.ts`'s `Bytes`, `Duration`, `U128`, `NonZero`, and status and future helpers. The Node-API and JSI loaders stay per family.

## Plan

- Follow the [epic](/quest/m1/ffi-rs/std-packages/README.md): the package holds only what is the same in every export, frees through the value's owner, and follows the epic's `0.<ABI>` + independent patch versioning and dependency-floor rules.
- The family's generated binding imports it instead of writing the runtime under its prefix, and `ffi/release/package.py` publishes it per the epic.

