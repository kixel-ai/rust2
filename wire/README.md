# rust2-wire

Run `rust2-wire lock --manifest-path path/to/Cargo.toml` to write `wire.json` beside the manifest. Commit it and run `rust2-wire check` from that directory to compare the current targets against it. Pass Cargo selections after `--`, for example `-- --lib --features async`. Use the same selection for both commands.

The wrapper reads module-level serde impls, including private and generic types. It follows references into workspace dependencies compiled in the same run. An opaque codec or unresolved reference fails the command and leaves the previous lock intact. The lock has separate input and output graphs. A nullable value can still have a required key. Untagged alternatives and flattened fields retain declaration order. For untagged inputs and flattened options, `check` also requires referenced input shapes to stay unchanged. A broader reader can capture a request that used to reach another variant or make a missing option appear present.

## Conversions

The input graph records `From` or `TryFrom` around the intermediate type’s schema. The output graph records `Into` or the ordinary derived representation independently. For the same wire type, adding `try_from` to a bare or infallible reader fails `check` because it can reject old values. Removing it passes. Changing the intermediate from `u64` to `u32` or a string fails even if the conversion kind stays the same.

The guarantee covers wire structure. A change inside a `TryFrom` body, such as tightening a rate limit, needs application tests. A passing check emits no validator warnings. Opaque intermediate codecs fail extraction at their source. Known leaves retain their wire constraints, including nonzero integers, URL strings and HTTP status numbers encoded by `http_serde::status_code`.
