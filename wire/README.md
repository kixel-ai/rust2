# rust2-wire

Run `rust2-wire lock --manifest-path path/to/Cargo.toml` to write `wire.json` beside the manifest. Commit it and run `rust2-wire check` from that directory to compare the current targets against it. Pass Cargo selections after `--`, for example `-- --lib --features async`. Use the same selection for both commands.

The wrapper reads module-level serde impls, including private and generic types. It follows references into workspace dependencies compiled in the same run. An opaque codec or unresolved reference fails the command and leaves the previous lock intact. The lock has separate input and output graphs. A nullable value can still have a required key. Untagged alternatives and flattened fields retain declaration order.

The draft represents a fallible conversion as `TryFrom` of the intermediate type. Its application-specific validation is unverified.
