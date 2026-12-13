# [S] Restore Windows compilation after Vango's ELF splice change

## Goal

Get `mise exec -- quest gate just vango test` past compilation on native Windows. [The warning fix](https://github.com/kixel-ai/rust2/pull/1783) reproduced E0433 on main because [ELF splicing](https://github.com/kixel-ai/rust2/pull/1753) uses Unix FileExt unconditionally in [elf.rs](/vango/crates/vango/src/splice/elf.rs).

## Plan

Keep Linux splice behavior and its tests intact. Verify that Windows builds both the Vango binary and its tests with warnings denied.

## Hosts

- windows
