# [XS] Stop mbx's test runs from holding the whole scheduler pool

## Goal

A compile on a host running mbx no longer waits out another build's whole nextest run, so
`just ci`'s ffi export lane overlaps its test lane and agents' compiles overlap other
agents' test runs.

## Plan

In the [measured overlap run](https://github.com/kixel-ai/rust2/blob/f2206295eeba53783660aae9d2c995f2804e5b94/quest/m0/test-verdict.md), a nextest run under
mbx's test runner held an `mbx reserve` of the whole pool (18 CPUs, 24 GiB) from 200 s to
the end of its 39 s of tests, and a facade check enqueued at 16 s was admitted at 242 s, as
the pool was released. In `just ci` the export lane's facade check took 1m41s and finished
just after the test lane's summary. dotfiles' `mbx/config.toml` sets `scheduler.tests = true`
because agents' parallel test runs otherwise oversubscribe the cores.

Decided 2026-11-29 (maintainer, /quest-run on [kixel-ai/rust2#1128](https://github.com/kixel-ai/rust2/pull/1128#issuecomment-7264508332)):
✅ ask mbx upstream ([jdx/mr-boxington](https://github.com/jdx/mr-boxington)) to admit a test
run's tests one at a time without holding the whole pool, tracked by a kixel-ai/dotfiles
quest (rejected: turn off `scheduler.tests` in dotfiles now, since agents' test runs would
oversubscribe the cores again; rust2 opts its own nextest runs out, since its tests would
skip the pool every other agent respects; leave it, since `just ci`'s lanes stay serialized).
The work lives in dotfiles, which owns mbx's configuration, so this quest only points at it.
That quest confirms the whole-run hold with a second overlap run before posting the ask.

## Waiting

- kixel-ai/dotfiles: a quest asks mbx upstream to admit a test run's tests one at a time
  without holding the whole pool, and dotfiles takes the mbx release that ships it; advance
  it by running `/quest-plan` in kixel-ai/dotfiles on the follow-up
  [kixel-ai/rust2#1128](https://github.com/kixel-ai/rust2/pull/1128) lists. Note that mbx 1.32.0
  adjusts Linux nextest CPU reservation to demand while keeping memory reserved, so separate CPU
  vs memory waits when verifying in mbx's scheduler log (and bump `.github/workflows/queue-build.yml`'s
  `jdx/mr-boxington-action` version alongside dotfiles). Check that a facade export started during
  a `just ffi test` is admitted before the test run ends, in mbx's scheduler log read during the
  run, and delete this quest.
