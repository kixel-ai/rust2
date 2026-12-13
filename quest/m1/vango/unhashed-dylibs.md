# [M] Build path-package dylibs and cdylibs under unhashed names in vango

## Goal

`vango build` writes path packages' `dylib` and `cdylib` outputs without the `-<metadata>` file name suffix, as Cargo's `use_extra_filename` does, so the identity the linker bakes into the library matches the uplifted name: the ELF `SONAME` of a `dylib` (rustc writes `libfoo-<meta>.so` today), the Apple install name `@rpath/libfoo-<meta>.dylib`, and the DLL name a Windows import library records. Today an application that links the library uplifted to `<profile>/` asks for the hashed file at run time, which a package shipping only the unhashed file lacks.

## Plan

- Omit `-C extra-filename` for Build-mode units whose crate types include `dylib` or `cdylib` and whose package is a path source, as Cargo does, and collect those units' outputs from `deps/` by their unhashed names. This replaces matching `-<meta>` in output collection, sidecar cleanup, and the dep-info path for these units.
- Units that write the same unhashed names to one `deps/` (such as a path dylib built with different features for host and build dependencies) overwrite each other, as under Cargo. Stamps must detect the overwrite and rebuild, not serve the other unit's file.
- Prove it with a test that reads the uplifted Linux `dylib`'s `SONAME` and checks it names the unhashed file, plus the existing `root_libraries_uplift_like_cargo` differential test.

## Related

- [PR #1727](https://github.com/kixel-ai/rust2/pull/1727) - found by its review: library uplift copies the files, but each keeps its hashed identity
