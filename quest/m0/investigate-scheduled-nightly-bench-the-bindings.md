# [M] Investigate scheduled Nightly / Bench the bindings, scheduled Nightly / Benchmark, and 9 more

## Goal

Kixel Quest measured what the Plan lists and filed it here on its own. For each finding:

1. Diagnose its cause, starting from the culprit's diff and sessions where it has them.
2. Have a second session, one that did not write the diagnosis, try to refute it, and diagnose again when it does.
3. Fix it, accept it with the reason recorded in this Plan, or improve on it further. A fix carries the measurement that shows it.

Then look past the finding: make the related improvements the diagnosis turns up where they fit here, and add the rest as follow-up quests.

## Plan

Each finding keeps the comment Kixel Quest finds it by, so a later run that sees it again adds its sighting here instead of filing it anew.

### `scheduled Nightly / Bench the bindings`: failure

<!-- kixel.quest finding {"series":"scheduled Nightly / Bench the bindings","culprit":null} -->

- Series: [`scheduled Nightly / Bench the bindings`](https://github.com/kixel-ai/rust2/actions/runs/46160797506/attempts/1).
- 2026-11-28: 1 against a baseline of 0, +1, at [`49339b0`](https://github.com/kixel-ai/rust2/commit/49339b0d1e725b1f1c21acb5ddde63b57d361235). Failed in run 46160797506 attempt 1; it last passed in run 45663277828, and the commits since are https://github.com/kixel-ai/rust2/compare/c33f92f1fc7b1e23530ec0fb95d57f54d82a8b5d...49339b0d1e725b1f1c21acb5ddde63b57d361235.

### `scheduled Nightly / Benchmark`: failure

<!-- kixel.quest finding {"series":"scheduled Nightly / Benchmark","culprit":null} -->

- Series: [`scheduled Nightly / Benchmark`](https://github.com/kixel-ai/rust2/actions/runs/46160797506/attempts/1).
- 2026-11-28: 1 against a baseline of 0, +1, at [`49339b0`](https://github.com/kixel-ai/rust2/commit/49339b0d1e725b1f1c21acb5ddde63b57d361235). Failed in run 46160797506 attempt 1; it last passed in run 46036149452, and the commits since are https://github.com/kixel-ai/rust2/compare/6148d502544699d2db19bc7fd51b7932a2216a4f...49339b0d1e725b1f1c21acb5ddde63b57d361235.

### `scheduled Nightly / Dispatch coverage (ffi)`: failure

<!-- kixel.quest finding {"series":"scheduled Nightly / Dispatch coverage (ffi)","culprit":null} -->

- Series: [`scheduled Nightly / Dispatch coverage (ffi)`](https://github.com/kixel-ai/rust2/actions/runs/46160797506/attempts/1).
- 2026-11-28: 1 against a baseline of 0, +1, at [`49339b0`](https://github.com/kixel-ai/rust2/commit/49339b0d1e725b1f1c21acb5ddde63b57d361235). Failed in run 46160797506 attempt 1; it last passed in run 46036149452, and the commits since are https://github.com/kixel-ai/rust2/compare/6148d502544699d2db19bc7fd51b7932a2216a4f...49339b0d1e725b1f1c21acb5ddde63b57d361235.

### `scheduled Nightly / Export moq-net to C++ (MSVC)`: failure

<!-- kixel.quest finding {"series":"scheduled Nightly / Export moq\u002dnet to C++ (MSVC)","culprit":null} -->

- Series: [`scheduled Nightly / Export moq-net to C++ (MSVC)`](https://github.com/kixel-ai/rust2/actions/runs/46160797506/attempts/1).
- 2026-11-28: 1 against a baseline of 0, +1, at [`49339b0`](https://github.com/kixel-ai/rust2/commit/49339b0d1e725b1f1c21acb5ddde63b57d361235). Failed in run 46160797506 attempt 1; no run in the window before passed it.

### `scheduled Nightly / Export to C under sanitizers and Miri`: failure

<!-- kixel.quest finding {"series":"scheduled Nightly / Export to C under sanitizers and Miri","culprit":null} -->

- Series: [`scheduled Nightly / Export to C under sanitizers and Miri`](https://github.com/kixel-ai/rust2/actions/runs/46160797506/attempts/1).
- 2026-11-28: 1 against a baseline of 0, +1, at [`49339b0`](https://github.com/kixel-ai/rust2/commit/49339b0d1e725b1f1c21acb5ddde63b57d361235). Failed in run 46160797506 attempt 1; it last passed in run 45033991257, and the commits since are https://github.com/kixel-ai/rust2/compare/e5d929538cf3883fbef522eecd4238488ba65fa0...49339b0d1e725b1f1c21acb5ddde63b57d361235.

### `scheduled Nightly / Export to Kotlin on Android`: failure

<!-- kixel.quest finding {"series":"scheduled Nightly / Export to Kotlin on Android","culprit":null} -->

- Series: [`scheduled Nightly / Export to Kotlin on Android`](https://github.com/kixel-ai/rust2/actions/runs/46160797506/attempts/1).
- 2026-11-28: 1 against a baseline of 0, +1, at [`49339b0`](https://github.com/kixel-ai/rust2/commit/49339b0d1e725b1f1c21acb5ddde63b57d361235). Failed in run 46160797506 attempt 1; it last passed in run 45236892776, and the commits since are https://github.com/kixel-ai/rust2/compare/76fa3c8352bcc051c3d5f21ef0263c68a305fd16...49339b0d1e725b1f1c21acb5ddde63b57d361235.

### `scheduled Nightly / Newest nightly`: failure

<!-- kixel.quest finding {"series":"scheduled Nightly / Newest nightly","culprit":null} -->

- Series: [`scheduled Nightly / Newest nightly`](https://github.com/kixel-ai/rust2/actions/runs/46160797506/attempts/1).
- 2026-11-28: 1 against a baseline of 0, +1, at [`49339b0`](https://github.com/kixel-ai/rust2/commit/49339b0d1e725b1f1c21acb5ddde63b57d361235). Failed in run 46160797506 attempt 1; no run in the window before passed it.

### `scheduled Nightly / Packages`: failure

<!-- kixel.quest finding {"series":"scheduled Nightly / Packages","culprit":null} -->

- Series: [`scheduled Nightly / Packages`](https://github.com/kixel-ai/rust2/actions/runs/46160797506/attempts/1).
- 2026-11-28: 1 against a baseline of 0, +1, at [`49339b0`](https://github.com/kixel-ai/rust2/commit/49339b0d1e725b1f1c21acb5ddde63b57d361235). Failed in run 46160797506 attempt 1; no run in the window before passed it.

### `scheduled Nightly / Shapes in every language`: failure

<!-- kixel.quest finding {"series":"scheduled Nightly / Shapes in every language","culprit":null} -->

- Series: [`scheduled Nightly / Shapes in every language`](https://github.com/kixel-ai/rust2/actions/runs/46160797506/attempts/1).
- 2026-11-28: 1 against a baseline of 0, +1, at [`49339b0`](https://github.com/kixel-ai/rust2/commit/49339b0d1e725b1f1c21acb5ddde63b57d361235). Failed in run 46160797506 attempt 1; no run in the window before passed it.

### `scheduled Nightly / Stage moq's API (Windows)`: failure

<!-- kixel.quest finding {"series":"scheduled Nightly / Stage moq's API (Windows)","culprit":null} -->

- Series: [`scheduled Nightly / Stage moq's API (Windows)`](https://github.com/kixel-ai/rust2/actions/runs/46160797506/attempts/1).
- 2026-11-28: 1 against a baseline of 0, +1, at [`49339b0`](https://github.com/kixel-ai/rust2/commit/49339b0d1e725b1f1c21acb5ddde63b57d361235). Failed in run 46160797506 attempt 1; it last passed in run 45863659128, and the commits since are https://github.com/kixel-ai/rust2/compare/b2f468c2363c7dc5c01a2eb581d24f4f5e264295...49339b0d1e725b1f1c21acb5ddde63b57d361235.

### `scheduled Nightly / Web binding in browsers`: failure

<!-- kixel.quest finding {"series":"scheduled Nightly / Web binding in browsers","culprit":null} -->

- Series: [`scheduled Nightly / Web binding in browsers`](https://github.com/kixel-ai/rust2/actions/runs/46160797506/attempts/1).
- 2026-11-28: 1 against a baseline of 0, +1, at [`49339b0`](https://github.com/kixel-ai/rust2/commit/49339b0d1e725b1f1c21acb5ddde63b57d361235). Failed in run 46160797506 attempt 1; it last passed in run 46036149452, and the commits since are https://github.com/kixel-ai/rust2/compare/6148d502544699d2db19bc7fd51b7932a2216a4f...49339b0d1e725b1f1c21acb5ddde63b57d361235.
