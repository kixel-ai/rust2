# [S] Run vango benchmarks from deeply nested worktrees

## Goal

Run the vango benchmarks from long checkout paths without exceeding the Unix socket path limit. Keep daemon endpoints private and independent across concurrent runs.

## Plan

[Metadata pipelining](https://github.com/kixel-ai/rust2/pull/1728) needed a short worktree to run the moq comparison. With a nested `.tmp/main` checkout, the benchmark's `run/a.sock` path was 106 bytes. The daemon first binds `run/.vXXXXXX/s` to set permissions before publishing the socket. That path took 110 bytes and Linux refused it with `AF_UNIX path too long`.

- Give the benchmark daemons and clients a shared short, private temporary directory for sockets, independent of the report and cache paths. Clean it up after the daemons exit, including on failure.
- Exercise startup and client connection from a checkout path longer than the platform's socket limit, including the peer daemon.
