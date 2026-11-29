# [M] Translate what moq's model calls that translation does not map

## Goal

`just ts census` at the model fixture's moq pin shows no refusal that is translation's own to
close: the 13 below, each a call or shape moq's model reaches that the translator or runtime
does not map yet. The census at moq `860db61` (2026-11-29) lists them with their spans in
`ts/target/census/model.md`.

## Plan

- `BTreeMap` and `BTreeSet` `PartialEq::eq` (`model/subscription.rs:20`,
  `model/track/demand.rs:979` and `:984`, `route/relay.rs:1308`) and `BTreeSet::append`
  (`route/node.rs:829`): map them into the runtime beside the collections it already has.
- `<Range as Default>::default` (`model/group.rs:4414`) and `str::parse::<Prefix>`
  (`path/prefix.rs:99`): the first is a std item to map; the second is `FromStr` through
  `parse`, which translation should resolve to the user's impl.
- `kio::clock::Rng::random` and `random_range` (`identity.rs:74`, `model/origin.rs:273`): kio's
  clock is a bind the model needs, which [ts-configless](/quest/m3/ts-configless.md) closes;
  this quest follows that decision and only adds the `rand` calls it leaves out.
- A field of `Duration` (`model/track/miss.rs:2018`) and a mutable reference passed on to a
  value with no place (`model/track.rs:14075` and `:14086`): each needs its own look at the
  construct before choosing between mapping it and asking moq to change it.
- Each lands as its own change with a differential case in the model fixture's harness, as
  [m2](/quest/m2/README.md)'s other children did; split this quest when one outgrows the rest.

Public API: the translator's output for moq-net's model.
