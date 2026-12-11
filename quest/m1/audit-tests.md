# [M] Audit test coverage

## Goal

Audit the repository's test coverage: find core behavior that lacks a test, tests that check implementation instead of behavior, and checks that never fail on a broken variant, then fix each gap or file it as a quest. This quest recurs: the PR that finishes a run re-creates this file at the same path with a later `## Scheduled` date, so the audit keeps running.

## Scheduled

- 2027-02-01 - staggered audit cadence (avoids deadlocking on recurring m0 quests)
