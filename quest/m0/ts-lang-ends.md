# [S] Shorten the rust2-ts lang/ends differential test

## Goal

In [the closure return PR](https://github.com/kixel-ai/rust2/pull/1757), nextest marked
`lang::ends` slow at 64.648 seconds on Linux. It finished last in a 64.658-second
suite even with the native modules built before nextest.

## Plan

Measure translation, snapshot comparison, type checking and differential execution
in [the language harness](/nightly/ts/tests/fixtures.rs), both alone and in the suite.
Reduce the measured bottleneck and compare the same runs again. Preserve every input,
the native comparison and the existing slow threshold.
