# [L] Dead-strip unused OpenH264 from net-only Apple callers

## Goal

A net-only Apple caller retains no avoidable OpenH264 assembly while one unified native library still serves callers using both codecs.

## Plan

Decided 2026-12-17 (afk, /quest-afk): Use link maps to find the first live reference and archive member that forces retention. Fix that producer or boundary while keeping the unified library.

Rebuild [the media fixture](https://github.com/kixel-ai/rust2/pull/1904) with `just ffi standin` and `bash bench/ffi/media.sh`. Match ThinLTO and codegen units for the full export and the small probe. Link `moq_net_Rate_from_kbps` and `moq_net_Rate_as_bps` with `-Wl,-dead_strip,-map,link.map` against macOS arm64 `c_archive` and iOS arm64 `staticlib` builds. Count live Wels symbols and bytes before the dead-stripped entries, separately from Opus and media entry points.

Trace extraction reasons, relocations, visibility and section boundaries. Remove proven unnecessary retention at the source without filtering required symbols or splitting the shipped library. Repeat the maps, compare sizes and execute a real two-codec caller against the same library. Check native behavior and preserve the small net-only control.

## Hosts

- macos - Apple link maps and iOS SDK
- aarch64 - native arm64 comparison

## Closes

- [#1907](https://github.com/kixel-ai/rust2/issues/1907)
