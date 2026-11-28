# [L] Speed up frame delivery and the browser codec

## Goal

Measure the cost a moq caller pays to deliver frames through generated
bindings and to process them with the generated browser codec. Aim for 100×
on the end-to-end workloads under the [performance plan](/quest/README.md#plan).
Finish at 100× or after shipping the worthwhile gain and recording the
measured costs that still limit frame delivery and codec performance.

## Plan

Use the [frame benchmark](/bench/ffi/README.md) for ready and suspended reads,
small and large payloads, and sustained delivery. For the browser, reuse
[the route comparison](/quest/m2/wasm/routes.md) and its matched profiles.
Compare each candidate against today's generated code on identical input;
native Rust on that input shows how much of the cost both paths share.

Attribute time to copies, crossings, allocation, wakeups, and codec work.
Prototype the largest avoidable cost, including API and caller changes such
as handing over a group of already-ready frames in one call. Measure delivery
latency as well as throughput so time spent waiting to fill a batch is visible.
Check contents, order, cancellation, and ownership against native behavior.
Record browser results in the existing route report and leave its choice of
translator or wasm to the browser gate.
