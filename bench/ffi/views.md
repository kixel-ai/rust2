# Call-scoped views for synchronous shared inputs

**Amend [round 3](/quest/m1/ffi-refs/README.md) for proven non-escaping inputs.**
Let callers pass a value for one call and still pass an existing checked reference
to the same function. On desktop a 256-byte input took 7.2 ns by tagged view
versus 96.5 ns to copy, lend, call and release in C, and 32.6 versus 133.4 ns in
the CPython projection. Both views allocated nothing. Keep explicit `.as_ref()`
for reuse. With 32 reads of a Python tuple of records, converting once and
forwarding won at 69.1 versus 99.2 ns per call and 4 versus 32 allocations per batch.

## Parameter rule

Apply the exception **per shared value argument** only when all of these hold.

- The call is synchronous. Exclude futures even if immediately ready. The input
  must be absent from the lenders of **every** [Function::slots](/ffi/ir/src/ir.rs)
  entry, including every tuple component and the error. A scalar success with
  an error borrowing the input still requires a checked reference. Require the
  extractor's proof, including transitive lifetime constraints. Exclude
  [interned inputs](/nightly/extract/src/collect.rs) and any borrow stored
  beyond the call, including inside a guard, iterator, callback or container.
- The binding can supply the same Rust value without moving handles, cloning,
  losing observable interior mutation or violating aliasing. Start with text,
  bytes, plain handle-free records and slices as below. Preserve existing
  automatic copying of eligible sized `Copy + 'static` values. Other shapes
  retain round 3 until equivalence is established.
- Storage stays live, aligned, immutable and at a stable address through return,
  including callbacks, reentry, concurrency and unwinding. Validate at conversion
  and use the checked representation. Pin or materialize an isolated call-local
  representation where necessary. If those guarantees cannot be made, require
  the existing explicit conversion. A temporary is never a returned or storable
  Rust reference. Keep escaping loans, mutable values, receivers and owned
  object handle rules unchanged.

Use a distinct input tag at the adapter boundary. The temporary arm can only
construct a borrow inside this call. The checked arm passes the original typed
reference through the normal liveness, alias and thread checks, including
reborrows of mutable references. Keep its owner live through the call.
Never invent a null-lender `std_ref` for a view. [Ref::is_owned](/ffi/std/refs.rs)
already interprets that as an owned handle. Buffer loans require a lender.
View storage must be non-consuming. [Buf::hold](/ffi/std/lib.rs#L723) consumes
an owned buffer, so it cannot borrow one on behalf of the temporary arm.
The original prototype dispatched to existing generated functions.
For several arguments, select each arm independently inside one adapter, retaining
all guards until return. Whole-function plain and checked twins alone cannot
express mixed inputs without combinatorial overloads. The [shared C adapter](/ffi/README.md)
adds these tags to checked twins before any of the six bindings migrate.
[Python](/ffi/py/src/lib.rs) and [Kotlin](/ffi/kt/src/lib.rs) also call generated
C functions internally.
[Final cleanup](/quest/m1/ffi-refs/remove-legacy-lender.md) retains their tagged
parameters when it deletes the legacy functions and renames the twins.

### Binding implications

Strict references give each binding one concrete type at the cost of explicit
construction and release for even a single read. Keep one signature with both
paths for eligible parameters. These are design implications, not measured
production bindings.

| Binding | How to pass a value or checked reference safely |
|---|---|
| C | A typed tagged argument at the call site. The caller keeps the pointed-to storage unchanged. Preserve the plain and checked controls in this experiment. |
| C++23 | Constrain one forwarding parameter to the supported value and reference types. Construct a span or string view inside the call, with the source alive and no concurrent writes. Never let a stored conversion capture a temporary pointer. |
| Swift | A borrowing generic capability can open contiguous storage inside a scoped closure. Keep pointers inside it, converting noncontiguous arrays or text as needed. Preserve exclusivity. |
| Go | Use a concrete discriminated argument with value and checked constructors, avoiding interface boxing. Pass only cgo-legal storage for the call, keep the source alive through return and isolate writable aliases. |
| Kotlin | A single capability for generated values and references, with value adapters for final JVM types. Hold JNI references, reject unpaired surrogates at conversion to checked text and encode valid scalars as UTF-8 and snapshot mutable arrays. Avoid critical pins across callbacks. |
| Python | A typed union and a runtime type check. Retain immutable bytes or cached UTF-8. As in [bytes_in](/ffi/py/runtime/python.rs), retain a Rust memoryview's backing owner and copy other buffers under the GIL before releasing it. |
| TypeScript | Discriminate branded checked values and references in the adapter. Use validated text and immutable storage. Copy into stable Wasm memory or native scratch when detachment, growth, sharing or reentry can invalidate a JS view. |

## Prototype measurements

Each cell is **wall ns / thread CPU ns / instructions per call / allocations per
batch**. A batch makes one or 32 calls on the same source. Plain calls generated
glue directly. View adds tagged dispatch to plain. Strict makes one loan per
batch, calls the generated `_ref` twin directly each time, then releases it.
Forward pays the same setup and release plus tagged dispatch to that twin.

| Binding | Input | Calls | Plain | View | Strict | Forward |
|---|---|---:|---:|---:|---:|---:|
| c | text | 1 | 11.9/9.3/298/0 | 15.1/14.9/333/0 | 105.1/105.1/1742/2 | 112.9/112.9/1759/2 |
| c | text | 32 | 8.7/8.7/264/0 | 13.2/13.2/299/0 | 43.8/43.7/522/2 | 51.1/51.1/539/2 |
| c | bytes | 1 | 3.9/3.9/121/0 | 7.2/7.0/156/0 | 96.5/96.4/1566/2 | 104.9/104.8/1583/2 |
| c | bytes | 32 | 3.3/3.3/87/0 | 10.1/10.1/122/0 | 44.0/43.5/516/2 | 51.1/51.1/533/2 |
| c | record | 1 | 2.9/2.9/85/0 | 10.8/10.8/111/0 | 97.9/97.9/786/1 | 110.9/110.8/803/1 |
| c | record | 32 | 1.7/1.7/51/0 | 7.7/7.7/77/0 | 26.5/26.5/263/1 | 59.2/59.2/280/1 |
| c | words | 1 | 3.0/3.0/89/0 | 7.2/7.2/124/0 | 218.7/205.9/971/2 | 183.2/183.2/988/2 |
| c | words | 32 | 1.8/1.8/55/0 | 10.6/10.6/90/0 | 67.2/66.8/285/2 | 123.0/123.0/302/2 |
| c | pairs | 1 | 8.0/8.0/270/1 | 14.6/14.6/305/1 | 144.2/144.2/1003/2 | 150.1/149.9/1020/2 |
| c | pairs | 32 | 6.5/6.5/236/32 | 13.2/13.2/271/32 | 73.5/73.0/288/2 | 89.6/89.6/305/2 |

| Binding | Input | Calls | Plain | View | Strict | Forward |
|---|---|---:|---:|---:|---:|---:|
| python | text | 1 | 36.4/36.4/973/0 | 37.9/37.9/1003/0 | 141.4/141.4/3027/4 | 149.8/149.8/3046/4 |
| python | text | 32 | 35.3/35.3/934/0 | 35.4/35.4/964/0 | 62.9/62.9/1195/4 | 75.0/75.0/1214/4 |
| python | bytes | 1 | 29.1/29.1/771/0 | 32.6/32.6/801/0 | 133.4/133.3/2826/4 | 141.3/141.3/2845/4 |
| python | bytes | 32 | 28.3/28.3/732/0 | 28.4/28.4/762/0 | 62.8/62.8/1189/4 | 74.7/74.7/1208/4 |
| python | record | 1 | 30.5/30.5/783/0 | 32.0/32.0/810/0 | 108.7/108.7/2091/3 | 114.5/114.5/2110/3 |
| python | record | 32 | 29.2/29.2/744/0 | 29.4/29.4/771/0 | 43.3/43.3/937/3 | 58.0/58.0/956/3 |
| python | words | 1 | 63.9/63.9/1822/0 | 66.2/66.2/1852/0 | 157.3/157.2/3305/4 | 167.6/167.4/3324/4 |
| python | words | 32 | 63.2/63.2/1783/0 | 64.9/64.9/1813/0 | 53.3/53.3/992/4 | 67.6/67.6/1011/4 |
| python | pairs | 1 | 97.6/97.6/3161/1 | 100.7/100.7/3191/1 | 185.6/185.6/4495/4 | 195.4/195.4/4514/4 |
| python | pairs | 32 | 96.5/96.4/3122/32 | 99.2/99.2/3152/32 | 54.8/54.7/1031/4 | 69.1/69.1/1050/4 |

The C tag added 26–35 instructions on the value path and 17 on the checked
path. The corresponding CPython deltas were 27–30 and 19. These include argument
packing and a forced out-of-line dispatch. Timing differences between close
paths are noisy on a shared machine. For example, C words strict took 192–335 ns
wall across five runs, so its apparent reversal against forward is poor evidence
for a faster adapter. All ten one-off views beat strict on both time and instructions.

**Forwarding has a cost.** At 32 calls per loan the C adapter took 59.2 vs
26.5 ns for a record, 123.0 vs 67.2 for words and 89.6 vs 73.5 for pairs.
Python forwarding added 12–15 ns per call across the five shapes. This trade-off
matters for callers that already hold references. The prototype passes the whole
union by value, including room for buffer ownership, across a forced call
boundary. A generated adapter could keep ownership in the caller and inline the
selection. Measure that implementation before assuming it recovers the gap.

### What the numbers include

- [The fixture](views/lib.rs) reads one byte of 256-byte ASCII text or raw
  bytes, sums a non-`Copy` pair of u32s, or reads the first of 32 words or
  pairs. [Generated glue](/ffi/c/src/glue.rs) borrows raw bytes and primitive
  slices in place, checks the unmarked text buffer for UTF-8 on each plain
  call and lifts the record by value. The converted slice collects a temporary
  Rust vector each time. No inference about larger payloads or transcoding.
- Strict text and bytes start from the same foreign storage, call `views_buf_copy`,
  create the lazy lender with `views_str_as_ref` (UTF-8 checked once) or
  `views_buf_as_ref`, then free the owned buffer after the last use.
  Records and slices use generated `_as_ref` and `_ref_free`, with an
  [Object](/ffi/std/lib.rs) holding the value and a [pooled node](/ffi/std/lend.rs).
  The measured steady-state allocations include the owner and any backing
  storage. A pooled node need not cause another heap allocation. Already-owned
  Rust buffers and previously validated text could reduce setup costs.
- [The driver](views/main.c) embeds CPython and calls real single-argument
  extension functions from C, excluding Python bytecode. It holds immutable
  inputs, uses cached Unicode UTF-8, lifts fixed-size tuples into stack storage,
  releases the GIL around the call and returns cached small integers. One capsule
  and its payload own a checked loan. The projection assumes trusted fixture
  shapes. It excludes general input checks, mutable-buffer copies and the
  eventual wrapper implementation. Every call checks its distinct expected
  result and every checked call verifies status.
- Measured 2026-12-16 UTC on desktop, Linux x86_64, Intel Core Ultra 7 270K Plus,
  Rust 1.98.1 release, GCC 16.2 `-O3`, CPython 3.14.10. After 128 warmup
  batches per case, median of five processes pinned to CPU 3, 262,144 calls
  per case, including loop and result checks. Independent Callgrind run via
  `just ffi count` and the repository hooks over 1,024 calls per case
  (Swole x86_64-f7bad430229a). Separate glibc run counts malloc, calloc and
  realloc calls over 1,024 batches with `PYTHONMALLOC=malloc`. These are
  allocation requests, not live bytes or cold pool startup.

## Reproduce

The current driver measures the legacy plain call and both arms of the generated
checked twin, labeled View and Loan. Loan includes conversion and release once
per batch. The tables above describe the earlier four-mode prototype and are
not timings of the generated adapter.

From the repo root on desktop with the pinned bench shell (glibc and `RUST2_VALGRIND_INCLUDE` for the hooks). The scratch justfile selects the fixture in place
of the moq programs for the existing count recipe. Raw results stay under
`.tmp/views/`. Choose an available CPU in [run.sh](views/run.sh) on other hosts.

```sh
nix develop .#bench --command quest gate bash -euc '
  bash bench/ffi/views/build.sh
  bash bench/ffi/views/compile.sh
  bash bench/ffi/views/run.sh
  python3 bench/ffi/views/report.py
'
```
