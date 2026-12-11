# [M] lite-json: generic and borrowed items, and one-direction types

## Goal

`lite_json::reflect!` covers the remaining derive shapes that `moq-auth`, `moq-net::stats`, and `rust2` use, so each can drop `serde_derive` from its build: generic items (`moq-auth`'s `access::Capped<P>`), items with lifetimes that borrow from their input or their owner (`moq-auth`'s `wire::WrittenPublish<'a>`, `rust2-ffi`'s `reuse::Inputs<'a>`, `rust2-pub`'s `report::Report<'a>`), and types written or read in one direction only (`#[derive(Serialize)]` alone, and `deserialize_with` with no writer, as `rust2-ir`'s `held`). Each stays verified by `lite/json/tests/differential.rs` against `serde_json`.

## Plan

- Generics: parse a `<...>` parameter list in `reflect!` and emit the `Reflect` impl with `T: Reflect` bounds; the tables are associated consts, which already accept generic fn pointers (`Option<T>`'s glue does so).
- Borrowed fields: `&'a str` and `Cow<'a, str>` write as strings; reading one borrows from the input when it holds no escape, as serde's `#[serde(borrow)]` does, which needs a lifetime on `from_str`'s result.
- One direction: split `Reflect` into a write table and a read table, or let a table mark a side missing and refuse that call at compile time.
- `moq-auth`'s `wire::Object<T>`, a hand-written impl that refuses the array form serde's derive accepts, wants a struct option for that refusal rather than generics; settle its name with the maintainer when this lands.

## Related

- [lite-json runtime parity](/quest/m2/rust-lite/reflection-json-runtime.md) - the other half of moq's adoption gate (`moq-dev/moq#11225`)
