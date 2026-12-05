# [M] Load the Node addon in several environments at once

## Goal

The Node binding's addon loads in any number of Node environments at once, such as `worker_threads` workers and the test runners' worker pools built on them, and in a new one after another exited. Each environment keeps its own runtime state (scratch memory, handle table, imports, worker threads, thread-safe function), freed or released as the environment is torn down, and every call and wakeup Rust makes from any thread reaches the JavaScript thread of the environment that gave the value it calls through.

Non-goals: a second copy of the binding in one environment (such as a test runner's fresh module registry over Node's cached addon), which still throws; freeing the Rust objects a torn-down environment's table still held; supporting Electron V8 sandbox external-buffer restrictions if Node-API cannot.

## Plan

Decided 2026-12-04 (maintainer, `/quest-plan` in `rust2`): ✅ harden agent-caller runtime traps in `m1` (rejected: leaving them as unscheduled issues).
Decided 2026-12-05 (maintainer, [PR #1403](https://github.com/kixel-ai/rust2/pull/1403#issuecomment-7442325016)): ✅ split the quest in three; this one keeps Node `worker_threads` (rejected: one quest resized [XL] after its blockers, one quest started now). Clearer `Status` errors and `std.StaticStr` / `std.StaticBytes` moved to their own quests.

- Move the process-wide statics of `ffi/runtime/std/node.rs` (`BASE`, `SCRATCH_STATE`, `TABLE`, `IMPORTS`, `ENV`, `HOME`, `WORKERS`, `INITIALIZED`, `REGISTERED`, the drain's wake) into one state per environment, made as the addon registers there and released by an environment cleanup hook.
- Route each call and wake from Rust by the token it carries: tokens come in blocks the addon hands each environment, never reused, so a token names its environment, or none once it exited.
- Prove it with a Node test running the api fixture's cases in several workers at once, beside the main thread, and loading again after they exit.
