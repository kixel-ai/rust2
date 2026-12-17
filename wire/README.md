# rust2-wire

Run `rust2-wire lock --manifest-path path/to/Cargo.toml` to write `wire.json` beside the manifest. Commit it and run `rust2-wire check` from that directory to compare the current targets against it. Pass Cargo selections after `--`, for example `-- --lib --features async`. Use the same selection for both commands.

The wrapper reads module-level serde impls, including private and generic types. It follows references into workspace dependencies compiled in the same run. An opaque codec or unresolved reference fails the command and leaves the previous lock intact. The lock has separate input and output graphs. A nullable value can still have a required key. Untagged alternatives and flattened fields retain declaration order. For untagged inputs and flattened options, `check` also requires referenced input shapes to stay unchanged. A broader reader can capture a request that used to reach another variant or make a missing option appear present.

## Axum routers

Select a fully qualified constructor in the primary crate. Use the same roots for all three commands. The optional second constructor declares receiving routes for outgoing webhooks. A route such as `/item.created` supplies the webhook key `item.created`. Only declarations selected by these constructors contribute schemas.

For write-only deliveries, the webhook constructor can instead return a tuple of `("event.name", function)` pairs. Each function declares a POST with a JSON writer and an acknowledgement reader. This avoids requiring `Deserialize` on a send-only payload or `Serialize` on an acknowledgement that the sender only reads. For example, `fn deliveries() -> impl Sized { (("item.published", publish),) }` can select `fn publish(_: axum::Json<Published>) -> axum::Json<Ack>`. An unlisted function, such as an audit event, is outside the contract.

```sh
rust2-wire lock --router service::routes --webhooks service::deliveries -- --lib
rust2-wire check --router service::routes --webhooks service::deliveries -- --lib
rust2-wire openapi --router service::routes --webhooks service::deliveries -- --lib
```

`openapi` prints OpenAPI 3.1 JSON to stdout. In router mode `wire.json` contains `paths`, `webhooks` and their directional `schemas`. A handler reads the request and writes the response. A webhook writes the delivery and reads the acknowledgement. The standalone Serde lock keeps its existing format. Operation IDs come from lower camel case handler names, qualified by module on collisions. Publication filters, credentials, default failures and open response enums belong to the application assembling the final document.

The driver evaluates expanded Axum builder chains and assignments to router fields in a derived-default table. Select the registration function before middleware wraps it. It follows literal routes, nesting, merging, method chains and single-method filters. It resolves path and query parameters, direct header reads, JSON bodies, thin wrappers, explicit statuses and JSON error arms. Raw string replies require a literal `text/plain` or `text/vtt` content type, optionally followed by `; charset=utf-8`. Use a typed JSON response for JSON media. A dynamic route, unverified codec, unknown wrapper, erased reply or unsupported OpenAPI representation fails extraction before the lock is replaced. In particular, a replayed response read from untyped storage cannot inherit the schema of a new write. The verified merge-patch reader and application helper admit omitted fields, clear optional or defaulted fields with null, reject unknown keys even when null, and replace arrays. Nested object merges that depend on current state are refused. Captures left to middleware remain required strings. A raw header map requires a verified use, and an optional identity can only be ignored when its extractor uses request extensions alone.

HTTP locks store named path, query and header fields. Regenerate earlier router locks with `lock`. Path captures can follow literal prefixes. Escaped braces, catch-alls and nested URL values are refused. Query fields can move or gain optional siblings without changing JSON array layouts on types used in bodies. A server can stop returning a status, and a webhook sender can start accepting one. HEAD responses keep their statuses but have no body. Output records permit additional properties unless the lock closes them. JSON float writers can produce null for non-finite values.

The [HTTP fixture](../nightly/driver/wire/tests/http.rs) runs requests against a live router and compares them with emitted schemas. Before cutover, compare the application’s assembled full and public documents against their published contracts, including operation IDs, session and bearer selection, MCP selection, error codes, schemas and webhook declarations. On the [consumer snapshot](https://github.com/moq-dev/moq.pro/commit/c7a376893791f5a28b34a0fbe6ea136002d3a25b), selecting `api::v1::routes::routes` refuses 19 erased or stored responses. Supplying typed signatures in a scratch copy exercises document assembly, but cannot establish [the live replay contract or publication parity](https://github.com/moq-dev/moq.pro/issues/7035).

## Conversions

The input graph records `From` or `TryFrom` around the intermediate type’s schema. The output graph records `Into` or the ordinary derived representation independently. For the same wire type, adding `try_from` to a bare or infallible reader fails `check` because it can reject old values. Removing it passes. Changing the intermediate from `u64` to `u32` or a string fails even if the conversion kind stays the same.

The guarantee covers wire structure. A change inside a `TryFrom` body, such as tightening a rate limit, needs application tests. A passing check emits no validator warnings. Opaque intermediate codecs fail extraction at their source. Known leaves retain their wire constraints, including nonzero integers, URL strings and HTTP status numbers encoded by `http_serde::status_code`.

## External JSON representations

`Union` records unordered alternatives. Input can gain alternatives and output can lose them. For example, `bytes::Bytes` accepts a string or an array of bytes and emits an array. Replacing it with `Vec<u8>` narrows input. Enabling `time/serde-human-readable` adds string input alongside tuple input and changes output to strings.

The driver resolves adapters in Serde's generated calls. It distinguishes chrono, jiff and time timestamp units, time ISO 8601, UUID text formats and compact arrays, and `serde_bytes` containers. A resolved `T::deserialize(d).map(Some)` takes the inner shape and rejects null unless that inner type accepts it. Other optional adapters may accept null. Omitting an adapted key still requires `#[serde(default)]` or a container default. Socket addresses are strings. Fractional seconds for standard-library durations are nonnegative. Regenerate older locks with `rust2-wire lock` to capture these distinctions.

## Struct inputs

Regenerate existing locks with `rust2-wire lock` before checking edits. Each record now requires a `layout`. Ordinary derived structs accept both objects and positional arrays, while writers emit objects. An optional object key can still occupy a required array slot. Only trailing fields with a field or container default can be left off an array. Reordering slots breaks input compatibility even when the object keys stay the same.

## moq-json

The [fixture](../nightly/driver/wire/tests/data/moq-json) contains the complete library lock and the private frame definitions from [moq-json at the wire pin](https://github.com/moq-dev/moq/blob/8f593eeda5f735f53eddd199c9e4b163beea3aa7/rs/moq-json/src/window/op.rs) under the included MIT license. This revision uses a deserialization seed for duplicate-key checking. The lock describes the Serde frames. Duplicate-key checks and window state transitions happen separately in the application.

CI runs `just driver test`, including the offline `moq::` tests that compile the copied `op.rs`, compare the frames with native Serde and check edits. Full-crate comparison is a manual step when updating the pin. Run these commands from the repository root with `rust2-wire` on the nightly toolchain and a local moq checkout at `~/work/moq`.

```sh
mkdir -p .tmp
tree=$(mktemp -d .tmp/moq-wire.XXXXXX)
git -C ~/work/moq archive 8f593eeda5f735f53eddd199c9e4b163beea3aa7 > "$tree/moq.tar"
tar xf "$tree/moq.tar" -C "$tree"
fixture=nightly/driver/wire/tests/data/moq-json
crate="$tree/rs/moq-json"
sed '/^#\[cfg(test)\]/,$d' "$crate/src/window/op.rs" | sed '$d' | cmp - "$fixture/op.rs"
rust2-wire lock --manifest-path "$crate/Cargo.toml" -- --lib --locked
cmp "$crate/wire.json" "$fixture/wire.json"
rust2-wire check --manifest-path "$crate/Cargo.toml" -- --lib --locked
```

## moq-auth

The [library lock](../nightly/driver/wire/tests/data/moq-auth/wire.json) covers the default library at [the same moq pin](https://github.com/moq-dev/moq/tree/8f593eeda5f735f53eddd199c9e4b163beea3aa7/rs/moq-auth). The lock and native samples are distributed under the included MIT license.

- `Ignored` consumes any present JSON input. A skipped output field contributes no key.
- A resolved `deserialize_map` visitor forwarding through `MapAccessDeserializer` becomes a fieldless object with the payload flattened into it. This preserves the positional input of the private derived records while refusing arrays at the public boundary.
- `Checked` attaches a named predicate to a structural shape. A change of predicate breaks compatibility. The [differential tests](../nightly/driver/wire/tests/lock/auth.rs) exercise the document predicates, including mutually exclusive legacy and current keys, canonical prefix lists, and link/peer consistency. The reader accepts bare prefixes and subtree patterns. The writer uses subtree patterns except at maximum depth. A capped role always includes both path and rate. A Grant publish object can instead carry hidden-path exclusions.
- The driver identifies handwritten implementations and local field calls through rustc and verifies the resolved moq-auth codec items and delegated helpers against separate SHA-256 digests in [auth.rs](../nightly/driver/wire/src/auth.rs). Fingerprints exclude comments, whitespace, and unrelated functions. A changed handwritten codec needs re-verification. The digests cover local source, with external leaf semantics established at the dependency versions in moq's lockfile. Inspect changes to helpers and dependencies before updating the pin. No application-level authorization or key validity is inferred from a passing structural check.

CI replays [native samples](../nightly/driver/wire/tests/data/moq-auth/samples.jsonl) offline. Four-column rows hold the input and native outputs for Claims, Scope and Grant. Three-column rows hold a type name, input and native output for other codecs. Null denotes rejection. CI does not regenerate the full lock, so rerun the archive comparison after driver changes. To verify a pin, run the following from the repository root in the dev shell. The script builds the native probe in a scratch copy, compares its output and both generated locks byte for byte, checks the unchanged library and each direction of request and grant field renames, then changes a delegated writer and checks atomic refusal.

```sh
mkdir -p .tmp
git -C ~/work/moq archive 8f593eeda5f735f53eddd199c9e4b163beea3aa7 --output="$PWD/.tmp/moq.tar"
cd nightly
export PATH="$RUST2_CARGO_SHIM:$RUST2_TOOLCHAIN/bin:$PATH"
quest gate cargo build -p rust2-wire-driver
quest gate python3 driver/wire/tests/data/moq-auth/verify.py ../.tmp/moq.tar target/debug/rust2-wire
```

## hang

The [full library lock](../nightly/driver/wire/tests/data/hang/wire.json) covers [hang at the moq wire pin](https://github.com/moq-dev/moq/tree/8f593eeda5f735f53eddd199c9e4b163beea3aa7/rs/hang) and its reachable path codecs. The fixture includes the MIT license.

- A direct call to a Serde remote derive uses the mirror’s field attributes under the target’s name. The collector follows the resolved inherent method. For `Catalog<E>` it also verifies the strict reader and follows `from_value` to the mirror. A second mirror in scope has no effect.
- Catalog input rejects duplicate keys at any depth and root versions above 4. Sections and entries require objects. Absent optional fields can have defaults even when their adapters reject explicit null.
- Each entry reader accepts either a current object with its derived payload or a future object with a version above 4 and arbitrary other members. Only current entries participate in rendition checks. Writers compute version 4 when the track differs from the map key. They reject caller-supplied entry versions and extensions that claim reserved root keys.
- [Handwritten contracts](../nightly/driver/wire/src/hang.rs) use the [same fingerprint verifier](../nightly/driver/wire/src/verify.rs) as moq-auth. Verify the helpers and pinned dependencies again when changing the pin. These contracts describe Serde, independent of playback and path resolution.

CI [replays the native results](../nightly/driver/wire/tests/lock/hang.rs) offline. The [probe](../nightly/driver/wire/tests/data/hang/native.rs) records raw JSON, read success, skipped IDs and versions, and successful writes or writer errors. Writer-only rows construct extension and entry collisions directly. To regenerate the observations and compare them and two fresh locks byte for byte, use the archive and driver built above, from `nightly` in the same shell. This also tests incompatible mirror and payload edits in each direction and verifies that changing a handwritten helper preserves the previous lock.

```sh
quest gate python3 driver/wire/tests/data/hang/verify.py ../.tmp/moq.tar target/debug/rust2-wire
```
