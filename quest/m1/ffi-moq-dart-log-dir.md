# [XS] Create the log directory before a Dart-only moq export

## Goal

`just ffi moq-export '' dart` from a fresh managed target writes `libmoq.so`, its build log
and `moq-native`, and exits 0.

## Plan

The Dart branch of the moq export (`ffi/justfile`, the `dart)` case) pipes Cargo into
`tee "$out/target/moq-build.log"`, and `tee` can open the log before Cargo creates
`$out/target`. A C#-only `bench-build` takes this branch with no Python build before it to
create the directory. The pipeline came from
[#1226](https://github.com/kixel-ai/rust2/pull/1226), and
[#1284](https://github.com/kixel-ai/rust2/pull/1284) reproduced the failure.

Create the directory right before the pipeline, as the nearby staticlib branch does, and
keep the pipeline's failure propagating. Verify the Dart-only and C#-only selections
from an evicted target.

## Closes

- [#1289](https://github.com/kixel-ai/rust2/issues/1289)
