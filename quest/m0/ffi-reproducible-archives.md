# [M] Make cold fixture archives reusable by C++ and Go links

## Goal

Two matched clean Linux checkouts produce identical fixture static libraries and staged archives so unchanged downstream links hit the cache.

## Plan

Decided 2026-12-17 (afk, /quest-afk): Correct the earliest producer that makes the archives differ. Keep content verification, debug information and link semantics intact.

Build the same revision with shared mbx and `MBX_TARGET_VIEWS=false` at two fresh paths. Match toolchain, flags, features and generated inputs. Compare the `api` glue `libapi.a`, its `llvm-objcopy` result, C++ object and actual link inputs. Resolve the first difference by archive order, member name and header, then object section, relocation or embedded path. Preserve duplicate member names when inspecting the archive.

Fix the input or generation step responsible. For the link comparison, use the same Vango daemon across checkouts, put `vango` on PATH and verify `vango exec --probe` succeeds so `rust2-step` delegates Go builds. Repeat cold and warm, verify identical digests and actual C++ and Go link hits, and change a linked input to prove the link misses. Exercise both consumers against the native transcript. Keep a reproducibility check at the responsible boundary.

## Hosts

- linux - match the reported archive and linker toolchain

## Closes

- [#1899](https://github.com/kixel-ai/rust2/issues/1899)
