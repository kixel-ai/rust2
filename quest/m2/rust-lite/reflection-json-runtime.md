# [M] lite-json: close the runtime gap to serde_json

## Goal

`lite-json`'s writes and reads cost no more instructions than `serde_json`'s on `lite/json/benches/codec.rs` under `swole sim`, so adopting it on moq's control plane (`moq-dev/moq#11225`) trades no runtime for its compile-time cut.

## Plan

- The baseline, from the PR that shipped the crate (`swole quick`, instructions per call): claims write 4,450 against 3,349, claims read 6,265 against 4,426, stats write 36,446 against 26,798, and stats read 72,013 against 41,405.
- `swole inspect` on the stats read puts the self cost in `De::string` (byte-at-a-time scanning, 11.2k instructions), `lex_number` (6.6k), `next_key` (7.2k), `members` (5.2k), and `fill_missing` (3.7k): scan strings and digits a word at a time, match keys against a per-struct table built at compile time (by length, then bytes) rather than a linear scan with alias lists, and skip `fill_missing`'s walk when every field was seen.
- On writes, store each field's pre-escaped `"name":` bytes in its table, and write integers through a two-digit lookup as `itoa` does.
- Keep every change behind the differential suite and Miri (`just lite miri`).
