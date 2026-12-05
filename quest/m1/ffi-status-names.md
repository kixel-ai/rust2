# [L] Name host-language methods and conflicting borrows in Status errors

## Goal

A failed `Status` check in every binding names the host-language type and method a caller called (such as Swift's `Counter.offset` or Kotlin's `Counter.offset`) instead of the raw C symbol (`api_Counter_offset`), and `Status::Exclusive` and `Status::Borrowed` name the handle or active future that holds the conflicting borrow, while `Status::Outlived` tells the caller its view was invalidated and to reacquire it (no holder exists to release), so an agent can fix the call from the message alone.

Non-goals: changing which calls carry `status`, which [ffi-status-stability](/quest/m1/ffi-status-stability.md) settles first.

## Plan

Decided 2026-12-05 (maintainer, [PR #1403](https://github.com/kixel-ai/rust2/pull/1403#issuecomment-7442325016)): ✅ split out of `m1/ffi-agent-hardening`, waiting on `m1/ffi-status-stability`, whose rewrite of every generator's status sites this would otherwise redo (rejected: one quest resized [XL]; one quest started now).

- Raise `Status` errors with the host-language type and method name across Swift, Kotlin, Python, Go, Dart, TypeScript (web and Node), JSI, C++, and C#, from the generated call site rather than the C symbol.
- Record the acquiring call on active borrows (in debug or checked builds, or behind an opt-in diagnostic) so a conflicting-borrow status names its holder. `<prefix>_status_message(status)` is static per status, so this needs a new C entry point carrying the holder.
- Cover it with a diagnostic message assertion in each binding's test.

## Required

- [Always emit status on handle-taking functions](/quest/m1/ffi-status-stability.md) - settles every generator's status sites first
