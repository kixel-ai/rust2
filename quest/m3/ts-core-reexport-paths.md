# [S] Name core's items by their own path in rust2-ts refusals

## Goal

A crate that depends on bytemuck, which re-exports `core` (`pub use ::core as __core`), makes [rust2-ts](/nightly/ts/README.md)'s refusals name core's items through that re-export, as `bytemuck::core::str::<impl str>::as_bytes_mut`, where they read `core::str::<impl str>::as_bytes_mut` before. rustc's visible-path printer picks the re-export. Every web-codecs consumer pulls bytemuck in. [kixel-ai/rust2#1655](https://github.com/kixel-ai/rust2/pull/1655) found this when it added bytemuck to the reject fixture, whose `expected.txt` now carries the re-exported paths. Refusals name std's and core's items by their own crate's path whatever a dependency re-exports, and the reject fixture's expectations go back to `core::...`.
