# lite-json

A JSON codec over static reflection tables, with no proc macro and no `syn`, for crates whose
JSON types cost more to compile than to run.

`lite_json::reflect! { ... }` wraps struct and enum definitions and emits, beside each, a static
table: every field's name (renamed at compile time), `core::mem::offset_of!` offset, type, and
default, and every enum variant's thin build and project fns. One non-generic serializer and
deserializer walk the tables through raw pointers, so a crate compiles one codec instead of a
`Serialize`/`Deserialize` visitor per type, and builds no proc-macro crate.

```rust
lite_json::reflect! {
    #[derive(Debug, PartialEq)]
    #[reflect(tag = "event", rename_all = "lowercase")]
    enum Event {
        Connect,
        Close { code: u32 },
    }

    #[derive(Debug, PartialEq)]
    struct Request {
        id: u64,
        #[reflect(flatten)]
        event: Event,
    }
}

let json = lite_json::to_string(&Request { id: 1, event: Event::Close { code: 4 } });
assert_eq!(json, r#"{"id":1,"event":"close","code":4}"#);
```

## Semantics

It writes what `serde_json::to_string` writes, byte for byte (floats through the same zmij
digits), and accepts exactly what `serde_json::from_str` accepts with serde's derives under the
same attributes, reading equal values. `tests/differential.rs` checks both on generated values,
their JSON's mutations, and random JSON, for every supported attribute; Miri runs the same
suite (`just lite miri`) over the raw-pointer writes and the drop guards that free a
half-built value on an error or a panic. Floats parse with correct rounding, as serde_json's
`float_roundtrip` feature does. Errors carry a kind and a byte offset rather than serde_json's
message text.

Supported: `bool`, integers through 64 bits and `usize`/`isize`, `f32`, `f64`, `char`, `String`,
`()`, `Option`, `Box`, `Vec`, `VecDeque`, `BTreeSet`, `HashSet`, `BTreeMap` and `HashMap` with
string or integer keys, tuples of two to six, and named, tuple, newtype, and unit structs and
enums with the attributes the crate docs list. A generic item, an unsupported attribute, or a
shape it cannot write (a flattened string, a tuple variant under `tag`, `deny_unknown_fields`
with `flatten`) is a compile error.

## Cost

`bench/lite/compile.py` builds a generated crate of 25 structs and 5 enums shaped like
moq-auth's wire types, once with serde's derives and serde_json and once with `reflect!`, and
counts the user-space instructions of a dev `cargo build` under `perf stat`, five alternating
trials each (the spread was under 0.1%):

| build | serde | lite-json | change |
|---|---|---|---|
| cold, dependencies included | 38.66G | 5.89G | -84.8% |
| warm, incremental, after touching the crate | 1.08G | 0.82G | -24.5% |
| rebuild of the crate, non-incremental | 5.69G | 3.60G | -36.8% |

Cold, the gap is `syn`, `quote`, `proc-macro2`, and `serde_derive`, which lite-json's build never
compiles. On the rebuild, rustc's own time falls from 0.64 s to 0.24 s (`-Ztime-passes`), its
codegen and LLVM passes from 0.155 s to 0.039 s, since the tables are data rather than
per-type visitor code; the rest of each rebuild is Cargo's fixed cost, the same on both sides.

Running costs more instructions than serde_json's monomorphized visitors, as `benches/codec.rs`
counts with `swole quick` (instructions per call, release build):

| benchmark | serde_json | lite-json |
|---|---:|---:|
| token claims, write | 3,349 | 4,450 |
| token claims, read | 4,426 | 6,265 |
| stats snapshot (16 tracks), write | 26,798 | 36,446 |
| stats snapshot (16 tracks), read | 41,405 | 72,013 |

So it suits control-plane JSON (tokens, config, stats exports), not a hot path, until
[the runtime quest](/quest/m2/rust-lite/reflection-json-runtime.md) closes the gap.
