# Phase 2 browser media and Worker crates over rust2-web-host

## Goal

Provide browser-only `wasm32-wasip1` Rust crates under `rust2/web/` for WebCodecs (`web/codecs`) and Worker `postMessage` transferables (`web/message`) built on [rust2-web-host](/quest/m0/web/host.md) with zero `wasm-bindgen` and zero pixel copies, enabling `moq` to retire its browser media orchestration (`js/watch` and `js/publish`, ~26k LOC) after Phase 1 retires the ~95k LOC protocol port.

Non-goals: unifying browser WebCodecs and native hardware codecs behind one lowest-common-denominator interface (superseded by deleting `web/kodecs` in [retire-legacy-web-crates](/quest/m0/web/retire-legacy-web-crates.md)), wrapping DOM/Canvas/CSS presentation UI (`js/ui`, custom elements), or competing with Phase 1 in `m0/web/`.

## Plan

Decided 2026-12-17 (maintainer, `/quest-plan` in `rust2`):
- ✅ Keep Phase 2 (`web-codecs` + `web-message`) in `m1` behind Phase 1 (`m0/web/`) so `moq` retires its ~95k LOC JS protocol port first without Phase 2 competing for `m0` slots (rejected: promoting Phase 2 into `m0`).
- ✅ Build a dedicated browser-only `web/codecs` crate over `rust2-web-host` + opaque `VideoFrame`/`AudioData` JS handles rather than forcing browser WebCodecs and native `kodecs`/`moq-video` behind one shared trait (rejected: unifying into `web/kodecs`).

## Related

- [Web runtime, WASM host platform, and moq browser cutover](/quest/m0/web/README.md) - Phase 1 (`m0/web/`) providing `rust2-web-host` and retiring `moq`'s JS protocol port first
