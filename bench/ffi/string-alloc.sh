#!/usr/bin/env bash
# Run from the repository root through nix develop --command quest gate bash bench/ffi/string-alloc.sh.
set -euo pipefail
dir="$PWD/.tmp/string-alloc"
mkdir -p "$dir/src"
cat >"$dir/Cargo.toml" <<'TOML'
[workspace]
[package]
name = "probe"
version = "0.1.0"
edition = "2024"
TOML
cat >"$dir/src/lib.rs" <<'RS'
use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};

struct Count;
#[global_allocator]
static COUNT: Count = Count;
static ALLOCS: AtomicUsize = AtomicUsize::new(0);
static FREES: AtomicUsize = AtomicUsize::new(0);
static LIVE: AtomicUsize = AtomicUsize::new(0);

// SAFETY: every operation forwards the original pointer and layout to System.
unsafe impl GlobalAlloc for Count {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        ALLOCS.fetch_add(1, Relaxed);
        LIVE.fetch_add(layout.size(), Relaxed);
        // SAFETY: the caller supplies a valid nonzero layout.
        unsafe { System.alloc(layout) }
    }
    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        FREES.fetch_add(1, Relaxed);
        LIVE.fetch_sub(layout.size(), Relaxed);
        // SAFETY: this allocation came from System with the same layout.
        unsafe { System.dealloc(ptr, layout) }
    }
}

pub fn allocs() -> usize { ALLOCS.load(Relaxed) }
pub fn frees() -> usize { FREES.load(Relaxed) }
pub fn live() -> usize { LIVE.load(Relaxed) }
pub fn text(present: bool, content: bool, capacity: usize) -> Option<String> {
    present.then(|| {
        let mut s = String::with_capacity(capacity);
        if content { s.push_str("海"); }
        s
    })
}
RS
export RUST2_STD="$PWD/ffi/std"
just ffi run --manifest-path "$dir/Cargo.toml" --out "$dir/out"
cd "$dir"
# Use the same no-feature release build twice, changing only the string constructor.
cp out/src/lib.rs generated.rs
for mode in before after; do
    if [[ $mode == before ]]; then
        sed 's/rt::Buf::copied_string(s)/rt::Buf::string(s)/' generated.rs >out/src/lib.rs
    else
        cp generated.rs out/src/lib.rs
    fi
    cargo build --locked --release --manifest-path out/Cargo.toml --target-dir build
    cp build/release/libprobe.so "$mode.so"
done
python3 - <<'PY'
import ctypes as c
import re
from pathlib import Path

class Buf(c.Structure):
    _fields_ = [('ptr', c.c_void_p), ('length', c.c_size_t), ('owner', c.c_void_p)]

contract = int(re.search(r'PROBE_CONTRACT .*?(0x[\da-f]+)', Path('out/include/probe.h').read_text())[1], 16)
for trial in range(5):
    for mode in ['before', 'after']:
        lib = c.CDLL(f'./{mode}.so')
        lib.probe_contract.restype = c.c_uint64
        assert lib.probe_contract() == c.c_uint64(~contract).value
        lib.probe_text.argtypes = [c.c_bool, c.c_bool, c.c_size_t]
        lib.probe_text.restype = Buf
        lib.probe_buf_free.argtypes = [Buf]
        lib.probe_buf_free.restype = None
        for counter in [lib.probe_allocs, lib.probe_frees, lib.probe_live]:
            counter.restype = c.c_size_t
        for present, content, cap in [(False, False, 0), (True, False, 0), (True, False, 71),
                                      (True, True, 3), (True, True, 71)]:
            start = lib.probe_allocs(), lib.probe_frees(), lib.probe_live()
            for _ in range(1000):
                buf = lib.probe_text(present, content, cap)
                assert bool(buf.ptr) == present
                assert c.string_at(buf.ptr, buf.length) == ('海'.encode() if content else b'')
                lib.probe_buf_free(buf)
            n = lib.probe_allocs() - start[0]
            assert n == lib.probe_frees() - start[1] and lib.probe_live() == start[2]
            if mode == 'after':
                assert n == 1000 * bool(cap)
            print(trial, mode, present, content, cap, n, 'allocs, 1000 calls, 0 errors')
PY
