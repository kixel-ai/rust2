# rust2-cancel-driver

See [rust2-cancel](../../../cancel/README.md) for the CLI and stable helper.

Cargo wraps workspace crates only. An explicit host target separates target
libraries and tests from procedural macros, build scripts and their dependencies.
The driver compiles its embedded helper as a target rlib, forces it into the
crate graph without adding a source name, and points direct helper dependencies
at that same rlib. The generated calls use the compiler's typed Rust ABI.
The path in rustc dep-info includes a hash of the driver and embedded helper.

The driver reads libtest markers after expansion. It wraps a test’s tail
executor call, leaving worker threads and setup calls alone. Tokio’s test
macro lends a pinned trait object to the executor. Wrapping the coroutine
before the macro pins it gives the guard ownership so it can drop the body
inside the runtime. A sidecar next to each libtest artifact carries Cargo’s
package and binary variables to the subprocesses.

The only query override is `optimized_mir`. At this stage borrow checking and
coroutine lowering have finished. The pass records suspended state stores
(states 0 through 2 are unresumed, returned and poisoned), and carries the source
location of assignments to the return place across control-flow joins in
other `Poll` bodies. A discriminant switch guards those probes. The guard alone
chooses when to cancel, after control returns from polling the root.
