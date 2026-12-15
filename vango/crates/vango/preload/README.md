Adapted from [cargo-swole](https://github.com/kixel-ai/swole/tree/2b03128bc6e6943b657108399c2cd980d406d7ba/crates/cargo-swole)
under MIT OR Apache-2.0, including the namespace and Landlock setup in
../src/harness/sandbox.rs. Only the deterministic test shim is built.
Vango collects runtime paths with seccomp, so the libc file hooks are omitted.
