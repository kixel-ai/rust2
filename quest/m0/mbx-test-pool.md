# [XS] Stop mbx's test runs from holding the whole scheduler pool

## Goal

A compile on a host running mbx no longer waits out another build's whole nextest run, so
`just ci`'s ffi export lane overlaps its test lane and agents' compiles overlap other
agents' test runs.

## Plan

In the one run measured ([test-verdict](/quest/m0/test-verdict.md)), a nextest run under
mbx's test runner held an `mbx reserve` of the whole pool (18 CPUs, 24 GiB) from 200 s to
the end of its 39 s of tests, and a facade check enqueued at 16 s was admitted at 242 s, as
the pool was released. In `just ci` the export lane's facade check took 1m41s and finished
just after the test lane's summary. dotfiles' `mbx/config.toml` sets `scheduler.tests = true`
because agents' parallel test runs otherwise oversubscribe the cores. Confirm the whole-run
hold with a second overlap run before changing anything.

## Waiting

- Maintainer: Under mbx, in the one run measured, a nextest run held the whole scheduler pool (18 CPUs, 24 GiB) for its whole run, so a compile enqueued meanwhile waited until the run ended: in `just ci` the ffi export lane's facade check waits out rust2's own test lane (1m41s), and on the shared host every agent's compile waits out any agent's test run. test-verdict's Plan asked rust2 to fix the facade check's cause, but the cause is in mbx's configuration (dotfiles' `mbx/config.toml`, `scheduler.tests = true`) and in mbx itself. How should it be fixed?
  - Ask mbx upstream to admit a test run's tests one at a time without holding the whole pool, tracked by a dotfiles quest (Recommended) - keeps the reason dotfiles turned `scheduler.tests` on (agents' parallel test runs oversubscribing the cores) and ends the stall for every repository, though only once upstream ships it
  - Turn off `scheduler.tests` in dotfiles now - ends the stall today, but agents' test runs oversubscribe the cores again, bounded only by `quest gate`'s load check when each starts
  - rust2 turns mbx's test scheduling off for its own nextest runs - unblocks rust2's lanes alone, while its tests skip the pool every other agent respects
  - Leave it - `just ci`'s lanes stay serialized under mbx, and the facade item stays open
