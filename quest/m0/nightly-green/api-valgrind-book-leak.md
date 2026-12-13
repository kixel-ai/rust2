# [M] The api fixture's C refs script leaks no Book under Valgrind

## Goal

The nightly `Export to C under sanitizers and Miri` job's `api_valgrind` test passes: Valgrind finds no definite or indirect leak in the api fixture's C program. Non-goals: loosening `--errors-for-leak-kinds` or suppressing the report.

## Plan

Found by [#1705](https://github.com/kixel-ai/rust2/pull/1705)'s branch nightly ([run 49076670884](https://github.com/kixel-ai/rust2/actions/runs/49076670884)), the first run in a while whose sanitize job got past mbx setup (main's [49033496746](https://github.com/kixel-ai/rust2/actions/runs/49033496746) failed there). Valgrind reports `104 bytes in 1 blocks are definitely lost`: the `Arc<rust2_std::Object<api::Book>>` that `Object::holding_by` (`ffi/std/src/lib.rs`) allocates under `api_Book_new`, called from `refs` in `ffi/fixtures/api/api.c` (line 430 then).

- Reproduce in the sanitize shell (`nix develop .#sanitize --command just ffi sanitize`, narrowed to `api_valgrind`), and find whether the C script never closes that `Book` (fix the script) or the glue drops the last handle without releasing the `Arc` (fix the glue, which would leak in every binding).
