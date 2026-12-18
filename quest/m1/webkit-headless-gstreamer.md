# [S] Probe and wire minimal GStreamer plugins into webkit-headless for WebCodecs

## Goal

Wire ABI-compatible nixpkgs GStreamer plugins (starting with software VP8) into the bench shell's `webkit-headless` wrapper and verify real WebCodecs encode/decode round-trips in `ffi/tests/codecs.ts`, or document a verified GStreamer ABI incompatibility in `nix/tools.nix`.

Non-goals: pulling the full `gst-plugins-base`/`good`/`bad`/`gst-libav` bundle unconditionally, changing Chromium, Firefox, or the default dev shell, or claiming Linux WPE coverage proves Safari codec support.

## Plan

Decided 2026-12-18 (maintainer, `/quest-import`): ✅ Plan probe and wire minimal GStreamer plugins — probe which GStreamer runtime Playwright's WPE MiniBrowser loads and, if ABI-compatible with nixpkgs' `gst_all_1`, wire a minimal plugin closure into `webkit-headless` only (starting with software VP8 and adding other verified codecs only if compatible) and replace `ffi/tests/codecs.ts`'s all-or-nothing WebKit flag with per-codec capability checks; if ABI-incompatible, record the exact loader error in `nix/tools.nix` and stop (rejected: pulling the full `gst-plugins-base`/`good`/`bad`/`gst-libav` bundle unconditionally; closing as not worth the closure cost).

- **Probe WPE GStreamer runtime:** inspect which `libgstreamer-1.0` and plugin scanner Playwright's pinned WPE `MiniBrowser` (wrapped by `webkit-headless` in `nix/tools.nix`, included only on Linux in `nix/shells.nix`'s `.#bench` shell) loads at runtime, and test loading a minimal software VP8 plugin from nixpkgs' `gst_all_1` with a fresh GStreamer registry.
- **If ABI-compatible:**
  - Export `GST_PLUGIN_SYSTEM_PATH_1_0` (and an isolated registry cache path if needed) scoped exclusively to `webkit-headless` in `nix/tools.nix`, starting with software VP8 and adding other codecs only as individually verified.
  - Replace `ffi/tests/codecs.ts`'s all-or-nothing `const runs = engine !== "webkit"` branch with explicit per-codec encode/decode expectations for the pinned WPE lane, proving real VP8 (and any other verified codec) encode/decode frame round-trips while retaining negative tests and unload cleanup checks. Log the pinned capability matrix clearly as Linux WPE coverage rather than Safari support.
  - Verify with `nix develop .#bench --command quest gate just ffi browsers` (`codecs_browsers`).
- **If ABI-incompatible:** record the exact GStreamer loader/ABI error in a comment on `webkit-headless` in `nix/tools.nix`, leave `ffi/tests/codecs.ts` green, and stop without widening the plugin closure.

## Hosts

- linux - `webkit-headless` (Playwright WPE MiniBrowser) is Linux-only in `nix/shells.nix`
- nix - `webkit-headless` is defined in `nix/tools.nix` and tested in the Nix `.#bench` shell

## Closes

- [#2006](https://github.com/kixel-ai/rust2/issues/2006)
