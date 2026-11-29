# [L] rust2-lean translates a type parameter's clone through an argument each caller fills

## Goal

rust2-lean translates a type parameter's `clone` so that it matches Rust at every instantiation, by construction rather than by a whole-program search for instantiations. A generic function that clones `T` takes a `Rust.Clone T` argument that each caller fills with the instantiated type's own `clone`: a copy for a type whose `clone` copies, and the translated `Clone` impl otherwise, such as a hand-written one that resets a field. The check that refuses a non-copying instantiation, and its census refusals, go away, and moq-net's Router methods that clone their `N` and `I` parameters keep translating, with moq unchanged.

## Plan

Decided 2026-11-29 (coordinator under afk, /quest-run, from [lean-router](/quest/m2/lean-router.md)'s ninth PR; open to the maintainer at review): ✅ make the clone sound locally, through an argument each caller fills (rejected: a walk of every function instance the package reaches, which that PR tried and three review rounds kept finding paths it missed, among them constants holding function pointers, vtables, drop glue, and promoted values, any of which silently counts a `clone` that does not copy as a copy; and refusing `T::clone` unless the parameter's bounds prove a copy, which would refuse about 35 of the Router's reached functions).

Today `main` translates a type parameter's `clone` as a copy and checks instantiations only where a body names the cloning function with its type arguments, generic callers included. It misses an instantiation only monomorphization resolves. Re-review lead 4, which moved here: `fn renew_of<G: Renew>(g: &G) -> G { g.renew() }` called at `Kept<Fresh>`, where `impl<T: Clone> Renew for Kept<T>` clones `T` and `Fresh`'s hand-written `clone` returns `Fresh(0)`, translates `Kept::renew` as a copy, so the Lean keeps `Fresh(5)`. Fixture cases for each path the walk had to cover (a trait bound, a generic constant's function pointer, `&dyn` and `Arc<dyn>` vtables, a destructor) belong in the differential test here, each now comparing values against native Rust rather than expecting a refusal.

- A class `Rust.Clone α` with `clone : α → Rust.M α`, or a plain function argument where a class would need instances the translation cannot name; decide by what a trait-bound call path such as `renew_of` needs.
- The caller's argument for a type parameter of its own passes its own binder on, which is what the propagation loop in `clone_instantiations` approximates today.
- The fixture and moq differential tests stay at 0 mismatches, and the Router census does not lose a function.

## Related

- [lean-router](/quest/m2/lean-router.md) - the Router translation whose ninth PR found the gap
