# [S] Build the shapes' Go driver for a maybe_N of a list of options

## Goal

The Go driver `ffi/tests/fixtures/shapes.rs` generates builds for every shape whose `Make` returns a list holding `Option`s, such as `Vec<Option<Option<usize>>>`, so the nightly `Shapes in every language` job's `go` test passes on every seed. Non-goals: changing the generated Go binding, or leaving the shape out.

## Plan

Found by [#1643](https://github.com/kixel-ai/rust2/pull/1643), whose runner probes at `a93e1a25` ([run 48959952774](https://github.com/kixel-ai/rust2/actions/runs/48959952774)) and on its own head ([run 48960458237](https://github.com/kixel-ai/rust2/actions/runs/48960458237)) failed `go build` of the driver on the shape `Vec<Option<Option<usize>>>`, drawn from `RUST2_SHAPES_SEED=20261211`:

```
./main.go:4603:59: in call to someOfNested, type []*std.Option[uint] of one(s.Make54(1)) does not match *std.Option[T] (cannot infer T)
```

- The `Kind::Maybe` arm of `go()` picks `someOfNested` whenever `Make`'s Go result type contains `std.Option[`, which also matches a slice (or map) of options. That wrapper takes a `*std.Option[T]`, so the driver does not compile.
- Before #1643 the job never reached the build: `go` ran past its 50-minute bound or the runner shut down first.

Steps:

- Add `Vec<Option<Option<usize>>>` to `gate()` so `just ci` covers it.
- Choose the wrapper from the parameter's held type rather than a substring of `Make`'s: where `Make` returns the held type itself, wrap it in `std.Some` (`someOfNested` only where `Make` returns a `*std.Option[T]` of it), and keep the handle cases as they are.
- Validate with `RUST2_SHAPES_SEED=20261211 just ffi shapes` reaching the Go program.
