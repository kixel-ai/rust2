# [M] Investigate scheduled Valgrind / Count

## Goal

Kixel Quest measured what the Plan lists and filed it here on its own. For each finding:

1. Diagnose its cause, starting from the culprit's diff and sessions where it has them.
2. Have a second session, one that did not write the diagnosis, try to refute it, and diagnose again when it does.
3. Fix it, accept it with the reason recorded in this Plan, or improve on it further. A fix carries the measurement that shows it.

Then look past the finding: make the related improvements the diagnosis turns up where they fit here, and add the rest as follow-up quests.

## Plan

Each finding keeps the comment Kixel Quest finds it by, so a later run that sees it again adds its sighting here instead of filing it anew.

### `scheduled Valgrind / Count`: failure

<!-- kixel.quest finding {"series":"scheduled Valgrind / Count","culprit":null} -->

- Series: [`scheduled Valgrind / Count`](https://github.com/kixel-ai/rust2/actions/runs/46165041941/attempts/1).
- 2026-11-28: 1 against a baseline of 0, +1, at [`7ad11a9`](https://github.com/kixel-ai/rust2/commit/7ad11a99e8c2b0ce85810f7527bf325e000b4622). Failed in run 46165041941 attempt 1; it last passed in run 45672554470, and the commits since are https://github.com/kixel-ai/rust2/compare/806d38490dbd8703c9a2d3ea704163fa5048e35d...7ad11a99e8c2b0ce85810f7527bf325e000b4622.
