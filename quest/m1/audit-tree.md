# [M] Audit the quest tree

## Goal

Audit the quest tree: find stale, duplicate, already-done, or mis-sized quests, broken `## Required` chains, and milestones out of priority order, then fix each in place. This quest recurs: the PR that finishes a run re-creates this file at the same path with a later `## Scheduled` date, so the audit keeps running.

## Scheduled

- 2027-02-08 - staggered audit cadence (avoids deadlocking on recurring m0 quests)
