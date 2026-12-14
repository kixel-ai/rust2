# [S] Preserve a file at the browser target path on Windows

## Goal

Fail without replacing a regular file when [rust2-ts](/nightly/ts/src/browser.rs) publishes its browser target directory. Keep concurrent Cargo directory creation working.

## Plan

[The race test work](https://github.com/kixel-ai/rust2/pull/1775) reproduced this on native Windows. Write a file at the requested target path and call `target_dir`. It returned success and replaced the file with a tagged directory. Cover the original bytes surviving both a pre-existing file and one created immediately before rename.

## Hosts

- windows
