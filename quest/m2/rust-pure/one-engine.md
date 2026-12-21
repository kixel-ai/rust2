# [L] One effect engine for the bindings and rust2-pure

## Goal

One module in `rust2-driver` computes what a function can do, and both the export's facts and `rust2-pure`'s checks read it. `nightly/extract/src/leaf.rs`, `leaf_impl`'s list of trusted std types, and `rust2-pure`'s own walker are gone. No fact or verdict changes without an explanation in the PR.

## Plan

Two walkers landed a day apart with different rules, so a fix to one misses the other.

- Summarize each function instance once as neutral events: panic by kind, allocation, deallocation, lock, host call, foreign callback, indirect call, loop or recursion, static, thread-local, assembly and missing MIR. Each keeps its first cause, so chains need no second walk.
- Each user picks what disqualifies. The differences to preserve:

| | Bindings' facts | rust2-pure |
|---|---|---|
| Unknown code | proves nothing | fails, or becomes the caller's obligation for purity |
| Loops, recursion | not `no_block` | allowed |
| Statics | not `leaf` | followed |
| Overflow checks | always on | the profile's |
| Std | prebuilt, so MIR can be missing | rebuilt with all MIR |
| Accepted sites, LLVM proofs | never count | count |

- Record how each result was proven (MIR, LLVM, or accepted with a reason). The export accepts MIR proofs only, since the other two do not bind the library that ships.
- Build on `reach::Graph`, keeping recursion and unresolved calls closed. Keep each driver's MIR flags and sysroot.
- Delete duplicates on the way: `leaf_impl` (`nightly/extract/src/collect.rs:3551`) in favor of walking the impl, and the looser of the two `builtin_derived` functions (`nightly/driver/src/lib.rs:43`, `collect.rs:8074`). Move `nightly/driver/src/cfg.rs` into `rust2-ts`, its only user.
- Verify that the api fixture's and moq facade's facts and the pure fixtures' verdicts match those before the change, or explain each difference. Compare the export's CPU time and peak memory before and after.

## Required

- [Make rust2-pure's panic check real lints](/quest/m2/rust-pure/panic-lints.md) - settles what the lints need from the engine
- [rust2-pure trusts definitions, not names](/quest/m2/rust-pure/trusted-names.md) - settles the shared trust rules
- [Fail an export that loses a proven fact](/quest/m1/mir-facts/lost-facts.md) - settles how causes are recorded
- [Test the provers against what proven code really does](/quest/m1/mir-facts/prover-oracle.md) - catches a proof the merge breaks
