# [M] Stop generated Swift from crashing Xcode's compiler

## Goal

moq's Swift binding builds optimized with the Xcode versions CI installs, in the export and as a Swift package consumer.

## Plan

Both jobs passed on Dec 20 and crash the Swift compiler since. [#2089](https://github.com/kixel-ai/rust2/pull/2089), which typed the errors of synchronous calls, is the only change to `ffi/swift` in between, so confirm it against the commit before it. The crashes are in different passes:

- [The package consumer](https://github.com/kixel-ai/rust2/actions/runs/50835384612/job/156957447507) (Xcode 27.1, optimized) dies in LLVM's coroutine splitting (`emitSetAndGetSwiftErrorValueAround`) on `MuxContainerTsRelease.new`, an async throwing function.
- [The Apple Clang export](https://github.com/kixel-ai/rust2/actions/runs/50835384612/job/156893201989) dies in `SILGenCleanup` on the check program's own `script() throws`.

Plan:

- Reduce each to a small file.
- Generate a form that avoids each crash without changing a public signature or its laziness. Keep the reduced files as fixtures, compiled as each job does.
- Prepare upstream reports for the maintainer to submit, and link them from the workaround so it can be removed later.

## Hosts

- macos - Xcode's compiler
