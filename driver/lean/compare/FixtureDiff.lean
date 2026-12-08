-- Replays native Rust's outcomes, from the fixture's `tests/lean_diff.rs`, against
-- rust2-lean's translation of the fixture's `cases`.
import Fixture
import Std.Data.HashMap
open fixture

-- The widest cases' tuples need more than the default to find their `DecidableEq`.
set_option synthInstance.maxSize 4096

abbrev D := StateT (List Int) (Except String)

def int : D Int := do
  match (← get) with
  | x :: xs => set xs; pure x
  | [] => throw "truncated case"
def nat : D Nat := do let x ← int; if x < 0 then throw "negative" else pure x.toNat
def bounded (bits : Nat) (f : Nat → α) : D α := do
  let n ← nat
  if n < 2 ^ bits then pure (f n) else throw s!"past u{bits}"
def u8 : D UInt8 := bounded 8 Nat.toUInt8
def u16 : D UInt16 := bounded 16 Nat.toUInt16
def u32 : D UInt32 := bounded 32 Nat.toUInt32
def u64 : D UInt64 := bounded 64 Nat.toUInt64
def u128 : D Rust.UInt128 := bounded 128 Rust.UInt128.ofNat
def i8 : D Int8 := do
  let x ← int
  if -128 ≤ x ∧ x < 128 then pure (Int8.ofInt x) else throw "past i8"
def i64 : D Int64 := do
  let x ← int
  if -2 ^ 63 ≤ x ∧ x < 2 ^ 63 then pure (Int64.ofInt x) else throw "past i64"
def i128 : D Rust.Int128 := do
  let x ← int
  if -2 ^ 127 ≤ x ∧ x < 2 ^ 127 then pure (Rust.Int128.ofInt x) else throw "past i128"
def boolean : D Bool := (· != 0) <$> int
def opt (d : D α) : D (Option α) := do if (← int) == 0 then pure none else some <$> d
def pair (a : D α) (b : D β) : D (α × β) := do let x ← a; pure (x, ← b)
def arr (d : D α) : D (Array α) := do
  let n ← nat
  let mut a := #[]
  for _ in [0:n] do a := a.push (← d)
  pure a
def rank : D cases.Rank := do pure { up := ← boolean, low := ⟨← i8⟩ }
def dur : D Rust.Duration := do pure ⟨← u64, ← u32⟩
def ordering : D Ordering := do
  match (← int) with
  | -1 => pure .lt
  | 0 => pure .eq
  | 1 => pure .gt
  | _ => throw "an ordering"
/-- A set native Rust built by `collect`, which holds a root only if it holds an item. -/
def set (d : D α) : D (Rust.BTreeSet α) := do let l := (← arr d).toList; pure ⟨l, !l.isEmpty⟩
/-- A map, as `set`. -/
def map (k : D κ) (v : D ν) : D (Rust.BTreeMap κ ν) := do let l := (← arr (pair k v)).toList; pure ⟨l, !l.isEmpty⟩
def ledger : D cases.Ledger := do
  pure { m := ← map rank u16, s := ← set u8, q := ⟨(← arr u8).toList⟩ }
def tally : D cases.lenses.Tally := do pure { hits := ← u16, last := ← u8 }
def peer : D cases.lenses.Peer := do
  pure { sent := ← map u8 (opt u16), answering := ← boolean }
def book : D cases.lenses.Book := do
  let tallies ← map u8 tally
  let nested ← map u8 (map u8 u16)
  let seeds ← map u8 (do pure (⟨← u16⟩ : cases.lenses.Seeded))
  let log ← opt (arr u8)
  let peers ← map u8 peer
  pure { tallies, nested, seeds, log, peers }
def result (a : D α) (e : D ε) : D (Except ε α) := do
  if (← int) == 0 then .error <$> e else .ok <$> a
def instant : D kio.clock.instant.Instant := do pure ⟨← u64⟩
def step : D cases.Step := do if (← int) == 0 then pure .Back else .Ahead <$> u16

/-- A panic's message, as its length and bytes. -/
def str : D String := do
  let n ← nat
  let mut bs := ByteArray.empty
  for _ in [0:n] do bs := bs.push (← nat).toUInt8
  match String.fromUTF8? bs with
  | some s => pure s
  | none => throw "message is not UTF-8"

/-- Checks the translation's outcome against native Rust's next, `0` and the message for a
panic, else `1` and the value. Divergence never matches. -/
def expect [BEq α] (what : String) (got : Rust.M α) (d : D α) : D (List String) := do
  let rust ← (if (← boolean) then Except.ok <$> d else Except.error <$> str)
  match got.run, rust with
  | some (.ok v), .ok w => pure (if v == w then [s!"+{what}"] else [s!"{what}: values differ"])
  | some (.error e), .error m => pure (if e = m then [s!"={what}"] else [s!"{what}: Lean threw {e}, Rust panicked with {m}"])
  | some (.ok _), .error m => pure [s!"{what}: Rust panicked with {m}, Lean returned"]
  | some (.error e), .ok _ => pure [s!"{what}: Lean threw {e}, Rust returned"]
  | none, _ => pure [s!"{what}: Lean diverged"]

def char : D Char := do
  let n ← nat
  if n.isValidChar then pure (Char.ofNat n) else throw "not a char"
def queue (d : D α) : D (Rust.VecDeque α) := do pure ⟨(← arr d).toList⟩
def held : D cases.calls.Held := do pure { n := ← u8, seen := ← arr u8 }
/-- A `Short` as native Rust made it: inline when it fits, a shared suffix, joined, or static. -/
def shortMade : D fixture_dep.short.Short := do
  let a ← str; let b ← str; let how ← u8
  if how == 3 then pure ⟨.Static a⟩ else
  match (cases.short.made a b how).run with
  | some (.ok x) => pure x
  | _ => throw "made: Lean failed where Rust returned"

open cases.text cases.adaptors in
def case : D (List String) := do
  match (← nat) with
  | 0 =>
    let rs ← arr (pair nat nat)
    pure (if rs.toList = Rust.debugEscaped.toList then ["+debugEscaped"] else ["debugEscaped: differs from Rust's"])
  | 1 => let v ← arr u8; let x ← u8; expect "shifted" (cases.shifted v x) (arr u8)
  | 2 => let v ← arr u8; let x ← u8; expect "reaches" (cases.reaches v x) boolean
  | 3 => let a ← arr u8; let b ← arr u8; expect "rising" (pure (cases.rising a b)) boolean
  | 4 => let v ← arr u8; expect "pair_sums" (cases.pair_sums v) (arr u16)
  | 5 => let v ← arr u8; expect "ends" (pure (cases.ends v)) (opt (pair u8 (pair u8 u8)))
  | 6 =>
    let v ← arr u8; let n ← u64
    expect "ranges" (cases.ranges v n) (pair u64 (pair u64 (pair u64 u64)))
  | 7 => let o ← opt u8; expect "must" (cases.must o) u8
  | 8 => let a ← u8; let b ← u8; expect "saturating" (pure (cases.saturating a b)) (pair u8 u8)
  | 9 => let a ← u8; let b ← boolean; expect "widen" (pure (cases.widen a b)) (pair u32 u8)
  | 10 =>
    let o ← opt u8; let b ← boolean
    expect "options" (cases.options o b) (pair boolean (pair (opt u16) (pair u8 (opt u8))))
  | 11 => let v ← arr u8; expect "shared" (pure (cases.shared v)) (arr u8)
  | 12 =>
    let m ← map rank u16; let s ← set u8; let r ← rank; let k ← u8
    expect "lookups" (pure (cases.lookups m s r k))
      (pair (opt u16) (pair boolean (pair boolean (pair u64 boolean))))
  | 13 =>
    let b ← boolean; let o ← opt u8
    expect "then_unwrap" (cases.then_unwrap b o) (opt u8)
  | 14 =>
    let ms ← u64; let ns ← u64; let s ← u64
    expect "spans" (pure (cases.spans ms ns s)) (pair dur (pair dur (pair dur (pair dur (pair dur dur)))))
  | 15 =>
    let a ← dur; let b ← dur; let k ← u32
    expect "sums" (pure (cases.sums a b k))
      (pair (opt dur) (pair (opt dur) (pair (opt dur) (pair dur (pair dur dur)))))
  | 16 =>
    let a ← dur; let b ← dur; let p ← pair u8 rank; let q ← pair u8 rank
    expect "compared" (pure (cases.compared a b p q))
      (pair boolean (pair boolean (pair boolean (pair boolean (pair dur (pair dur (pair ordering (pair boolean boolean))))))))
  | 17 =>
    let l ← ledger; let r ← rank; let v ← u16; let k ← u8
    expect "edit" (pure (l.edit r v k))
      (pair (pair (opt u16) (pair (opt (pair rank u16)) (pair (opt u16) (pair boolean (pair boolean (opt u8)))))) ledger)
  | 18 =>
    let l ← ledger; let x ← u8
    expect "queue" (pure (l.queue x)) (pair (pair (opt u8) (pair boolean u64)) ledger)
  | 19 =>
    let l ← ledger; let r ← rank
    expect "peeks" (cases.peeks l r)
      (pair (opt (pair rank u16)) (pair (arr rank) (pair (arr u16) (pair (arr (pair rank u16))
        (pair (opt u8) (pair (arr u8) (pair (arr u8) u16)))))))
  | 20 =>
    let b ← book; let k ← u8; let n ← u16
    expect "bump" (b.bump k n) (pair (opt u16) book)
  | 21 =>
    let b ← book; let k ← u8; let j ← u8
    expect "touch" (b.touch k j) (pair (result u8 u8) book)
  | 22 =>
    let b ← book; let k ← u8
    let moved ← expect "moved_key" (pure (b.moved_key k)) (pair (opt u8) book)
    let vacant ← expect "seed_vacant" (pure (b.seed_vacant k)) (pair boolean book)
    pure (moved ++ vacant)
  | 23 =>
    let b ← book; let k ← u8; let j ← u8
    expect "count" (b.count k j) (pair (pair u16 u16) book)
  | 24 =>
    let b ← book; let x ← u8
    expect "logs" (pure (b.logs x)) (pair (pair (arr u8) (pair (opt (arr u8)) tally)) book)
  | 25 =>
    let b ← book; let k ← u8; let f ← opt u16; let named ← boolean
    expect "eager" (b.eager k f named) (pair (pair u16 u8) book)
  | 26 =>
    let i ← instant; let d ← dur; let j ← u64
    expect "ticks" (pure (cases.ticks i d j)) (pair (opt u64) (pair u64 (pair dur u64)))
  | 27 =>
    let o ← opt u16; let n ← opt u64
    expect "passed" (cases.passed o n)
      (pair (opt (do pure (⟨← u16⟩ : cases.lenses.Seeded))) (pair (opt dur) (pair (opt (opt u16))
        (pair (opt (result u16 u8)) (pair (opt step) (opt u16))))))
  | 28 => let d ← dur; expect "nanos" (pure (cases.nanos d)) (pair u128 (pair u128 u128))
  | 29 =>
    let a ← u128; let b ← u128; let s ← u32
    expect "wide_bits" (cases.wide_bits a b s) (pair u128 (pair u128 (pair u128 (pair u128 (pair u128 (pair u128 u128))))))
  | 30 =>
    let a ← u128; let b ← u128
    expect "wide_order" (pure (cases.wide_order a b))
      (pair (opt u128) (pair (opt u128) (pair u128 (pair u128 (pair u128 (pair u128 (pair boolean ordering)))))))
  | 31 => let a ← u128; let b ← u128; let op ← u8; expect "wide_arith" (cases.wide_arith a b op) u128
  | 32 => let x ← i128; let y ← i128; let op ← u8; expect "signed_arith" (cases.signed_arith x y op) i128
  | 33 =>
    let x ← i128; let y ← i128; let s ← u32
    expect "signed_bits" (cases.signed_bits x y s)
      (pair i128 (pair i128 (pair i128 (pair i128 (pair boolean (pair ordering (pair i128 i128)))))))
  | 34 =>
    let a ← u128; let x ← i128
    expect "wide_casts" (pure (cases.wide_casts a x))
      (pair u64 (pair i64 (pair i128 (pair u128 (pair (opt u64) (pair (opt i64) (pair (opt u128)
        (pair (opt i128) (pair u128 i128)))))))))
  | 35 => let s ← str; expect "measure" (pure (measure s)) (pair u64 (pair boolean (arr u8)))
  | 36 =>
    let s ← str; let b ← u64; let e ← u64; let how ← u8
    expect "cut" (cut s b e how) str
  | 37 =>
    let s ← str; let c ← char; let p ← str; let i ← u64
    expect "search" (pure (search s c p i)) (pair (opt u64) (pair boolean (pair boolean (opt u8))))
  | 38 => let v ← arr u8; let x ← u8; expect "tails" (tails v x) (pair u64 u64)
  | 39 =>
    let v ← arr u8; let x ← u8
    expect "bumped" (do pure (← last_bumped v, ← find_bumped v x)) (pair (opt u8) (opt u8))
  | 40 =>
    let n ← u8; let v ← arr u8; let m ← map u8 u16; let s ← set u8; let o ← opt u8; let q ← queue u8
    expect "loops" (loops n v m s o q) (pair u16 (pair u16 (pair u16 (pair u16 u16))))
  | 41 => let n ← u8; expect "countdown" (countdown n) u16
  | 42 => let c ← char; expect "classify" (pure (classify c)) (pair u8 (pair u32 (pair u8 (pair i8 (pair i64 char)))))
  | 43 => let s ← str; let b ← u8; expect "shadowed" (pure (shadowed s b () () () ⟨b⟩ () ⟨none, b⟩)) (pair boolean (pair char (pair u8 u8)))
  | 44 =>
    let v ← arr u8; let x ← u8
    expect "sift" (pure (sift v x))
      (pair (arr u8) (pair (arr u8) (pair (arr u8) (pair (opt u8) (opt u8)))))
  | 45 =>
    let v ← arr u8; let x ← u8
    pure ((← expect "filtered" (filtered v x) (arr u8))
      ++ (← expect "any_filtered" (any_filtered v x) boolean)
      ++ (← expect "find_filter_mapped" (find_filter_mapped v x) (opt u8))
      ++ (← expect "find_mapped" (find_mapped v x) (opt u8))
      ++ (← expect "found" (found v x) (opt u8)))
  | 46 =>
    let v ← arr u8; let w ← arr u8; let x ← u8
    pure ((← expect "flat_runs" (flat_runs v x) (arr u8))
      ++ (← expect "flat_back" (flat_back v x) (pair (arr u8) (opt u8)))
      ++ (← expect "flat_first" (flat_first v x) (opt u8))
      ++ (← expect "flat_inner" (flat_inner v w) (pair u64 boolean)))
  | 47 =>
    let v ← arr u8; let x ← u8
    pure ((← expect "least" (least v x) (pair u8 (pair u16 (pair (opt u8) (opt u8)))))
      ++ (← expect "sum_lazy" (sum_lazy v x) u8)
      ++ (← expect "least_lazy" (least_lazy v x) (opt u8)))
  | 48 =>
    let m ← map u8 u16; let a ← u8; let b ← u8
    expect "sources" (sources m a b)
      (pair (arr u8) (pair (arr u8) (pair (arr u16) u64)))
  | 49 =>
    let v ← arr u8; let x ← u8; let s ← set u8
    let ms ← arr (map u8 u16)
    pure ((← expect "gather" (gather v s ms)
        (pair (set u8) (pair (set u8) (pair (arr u8) (pair (arr u64) (pair (arr u8) (pair (arr u16) boolean)))))))
      ++ (← expect "peeked" (pure (peeked v x)) (pair (opt u8) (arr u8)))
      ++ (← expect "peeked_lazy" (peeked_lazy v x) (opt u8))
      ++ (← expect "peeked_rest" (peeked_rest v x) (pair (opt u8) (arr u8))))
  | 50 =>
    let a ← u8; let b ← u8; let e ← boolean
    let evens ← expect "evens" (evens (a, b, e)) u64
    let left ← u16; let step ← u8; let x ← u8
    pure (evens
      ++ (← expect "fall_sum" (fall_sum left step) u8)
      ++ (← expect "fall_least" (fall_least left step x) (opt u8))
      ++ (← expect "fall_min" (fall_min left step) (pair (opt u8) u64))
      ++ (← (do
        let n ← nat; let v ← arr u8; let k ← u8
        let rs ← (List.replicate n ()).toArray.mapM fun _ => pair u64 u64
        pure ((← expect "first_range" (pure (first_range rs)) (opt u64))
          ++ (← expect "held" (pure (held (v.map (⟨·⟩)) ⟨k⟩)) (arr u8))))))
  | 51 =>
    let o ← opt u8; let p ← opt u8; let x ← u8; let op ← u8
    let chained ← expect "chained" (cases.options.chained o p x)
      (pair (opt u8) (pair boolean (pair u16 (pair (opt u8) (opt u8)))))
    let panics ← expect "chained_panics" (cases.options.chained_panics o p x op) (opt u8)
    let paired ← expect "paired" (pure (cases.options.paired o p x)) (pair (opt u8) (pair (opt (pair u8 u8)) (opt u8)))
    let filtered ← expect "filter_panics" (cases.options.filter_panics o x) (opt u8)
    let pv ← arr u8
    let positions ← expect "positions" (cases.options.positions pv x op) (opt u64)
    let b ← boolean; let ready ← boolean
    let madeThen ← expect "made_then" (cases.options.made_then b ready x) (opt u8)
    let madeOrElse ← expect "made_or_else" (cases.options.made_or_else o ready x) (opt u8)
    let n ← opt (opt u8)
    let nested ← expect "nested" (pure (cases.options.nested n)) (pair boolean (pair (opt u8) (opt u8)))
    let v ← arr u8; let w ← arr u8; let s ← set u8; let k ← u8
    let kept ← expect "kept" (cases.options.kept v w s k) (pair (arr u8) (pair boolean (pair boolean (opt u8))))
    let pairs ← arr (pair u8 u8); let y ← u8
    pure (chained ++ panics ++ paired ++ filtered ++ positions ++ madeThen ++ madeOrElse ++ nested ++ kept
      ++ (← expect "distinct" (cases.options.distinct pairs y)
        (pair boolean (pair u64 (pair boolean (pair boolean u8))))))
  | 52 =>
    let b ← book; let k ← u8; let j ← u8; let by_ ← arr u16; let x ← u16
    let ended ← expect "end" (b.«end» k j) (pair boolean book)
    let raised ← expect "raise" (b.raise k j by_) (pair (result u16 u8) book)
    let unsent ← expect "unsend" (b.unsend k j)
      (pair (pair (opt u16) (pair (opt u16) (pair (opt (pure ())) (opt u8)))) book)
    let retold ← expect "retell" (b.retell k j x) (pair (result boolean u8) book)
    pure (ended ++ raised ++ unsent ++ retold ++ (← expect "drain" (b.drain k) (pair (pair (pair (arr u8) (opt (do pure (⟨← u16⟩ : cases.lenses.Seeded)))) (pair (opt u8) (opt u8))) book)))
  | 53 =>
    let v ← arr u8; let a ← u8; let b ← u8
    let direct ← expect "direct" (cases.calls.direct v a b) (pair boolean (pair u8 u64))
    let h ← held; let m ← map u8 u8; let k ← u8; let by_ ← u8
    let bumped ← expect "bumped" (cases.calls.bumped a h m k by_) (pair u8 (pair held (pair (map u8 u8) u8)))
    let hs ← map u8 held
    let released ← expect "released" (cases.calls.released hs k by_)
      (pair (map u8 held) (pair boolean (pair boolean boolean)))
    let applied ← expect "applied" (cases.calls.applied a b) (pair u8 (pair u8 (pair u8 u8)))
    let adapted ← expect "adapted" (cases.calls.adapted a b) (pair u8 (pair (pair u8 u8) (pair u8 u8)))
    let layouts ← expect "layouts" (cases.calls.layouts a b) (pair u8 (pair (pair u8 u8) (pair u8 u8)))
    let guarded ← expect "guarded" (cases.calls.guarded a b) u8
    pure (direct ++ bumped ++ released ++ applied ++ adapted ++ layouts ++ guarded)
  | 54 =>
    let n ← u64; let x ← u8; let y ← u8; let w ← arr u8
    let first ← expect "first" (cases.steps.first n) (opt u64)
    let sum ← expect "steps sum" (cases.steps.sum n) u8
    let anyAll ← expect "any_all" (cases.steps.any_all n x y) (pair boolean boolean)
    let searched ← expect "searched" (cases.steps.searched n x y)
      (pair (pair boolean u8) (pair (opt u64) (pair (opt u8) (opt u32))))
    let backwards ← expect "backwards" (cases.steps.backwards n x) (pair (arr u8) (arr u8))
    let kept ← expect "kept" (cases.steps.kept n x) (set u8)
    let gathered ← expect "gathered" (cases.steps.gathered n x w) (pair (arr u8) (pair (arr u8) (arr u8)))
    let read ← expect "read" (cases.steps.read n x)
      (pair (pair (opt u8) (opt u8)) (pair u64 (pair (opt u8) (pair (opt u8) u8))))
    pure (first ++ sum ++ anyAll ++ searched ++ backwards ++ kept ++ gathered ++ read)
  | 55 =>
    let s ← str; let n ← u64
    let within ← expect "within" (cases.scans.within s n) boolean
    let left ← u16; let step ← u8; let x ← u8; let y ← u8
    let fallen ← expect "fallen" (cases.scans.fallen left step x y) (pair boolean (pair boolean boolean))
    let v ← arr u8; let d ← u8; let n ← u64; let t ← u64
    let totals ← expect "totals" (cases.scans.totals v d n t) (pair boolean boolean)
    let w ← arr u8; let up ← boolean; let y ← u8
    let picked ← expect "picked" (cases.scans.picked v w up y) boolean
    let wide ← u64; let first ← u64
    let firstBefore ← expect "first_before" (cases.scans.first_before wide first) boolean
    let d ← u8
    let stepped ← expect "stepped" (cases.scans.stepped v d y) boolean
    pure (within ++ fallen ++ totals ++ picked ++ firstBefore ++ stepped)
  | 56 =>
    let x ← u8
    let copied ← expect "dup_pair" (cases.dup_pair x) (pair u8 u8)
    let bound ← expect "trait_clone" (cases.cloning.trait_clone x) u8
    let constant ← expect "constant_clone" (cases.cloning.constant_clone x) u8
    let borrowed ← expect "dyn_clone" (cases.cloning.dyn_clone x) u8
    let lifetimes ← expect "bound_lifetimes" (cases.cloning.bound_lifetimes x x) u8
    let shared ← expect "arc_clone" (cases.cloning.arc_clone x) u8
    let dropped ← expect "drop_clone" (cases.cloning.drop_clone x) u8
    let derived ← expect "derived_clone" (cases.cloning.derived_clone x) (opt u8)
    let selected ← expect "selected_clone" (cases.cloning.selected_clone x) u8
    let marked ← expect "marked_clone" (cases.cloning.marked_clone x) u8
    let lazy ← expect "lazy_clone" (cases.cloning.lazy_clone x 255) boolean
    let flat ← expect "flat_clone" (cases.cloning.flat_clone x) boolean
    let map ← expect "map_clone" (cases.cloning.map_clone x) (opt u8)
    let dup ← expect "bound_dup" (cases.cloning.bound_dup x) u8
    pure (copied ++ bound ++ constant ++ borrowed ++ lifetimes ++ shared ++ dropped ++ derived ++ selected ++ marked ++ lazy ++ flat ++ map ++ dup)
  | 57 =>
    let v ← arr u8; let s ← arr u8; let x ← u8
    let values := v.map cases.cloning.Zeroed.mk
    let zeroed := cases.cloning.Zeroed.mk <$> u8
    let copied ← expect "extend_copy" (cases.cloning.extend_copy values (s.map cases.cloning.Zeroed.mk)) (arr zeroed)
    let refs ← expect "extend_refs" (cases.cloning.extend_refs values ⟨x⟩) (arr zeroed)
    let set ← expect "extend_set" (cases.cloning.extend_set ⟨x⟩) (opt zeroed)
    let again ← expect "again_reset" (cases.cloning.again_reset ⟨x⟩) (arr (cases.cloning.Fresh.mk <$> u8))
    let counted ← expect "scan_counted" (cases.scans.scan_counted v) u64
    let looped ← expect "scan_looped" (cases.scans.scan_looped v) u8
    let flat ← expect "flat_lazy" (cases.cloning.flat_lazy v s) u64
    let made ← expect "made" (pure (cases.cloning.made v)) boolean
    pure (copied ++ refs ++ set ++ again ++ counted ++ looped ++ flat ++ made)
  | 58 =>
    let m ← map u8 u8; let s ← set u8; let v ← arr u8; let k ← u8; let a ← u8; let b ← u8
    let checks := [
      ← expect "ranged" (cases.roots.ranged m s a b) (pair (arr u8) (arr u8)),
      ← expect "new_map" (cases.roots.new_map a b) u64,
      ← expect "default_map" (cases.roots.default_map a b) u64,
      ← expect "taken" (cases.roots.taken m a b) (pair u64 u64),
      ← expect "removed" (cases.roots.removed m k a b) u64,
      ← expect "popped" (cases.roots.popped m k a b) u64,
      ← expect "retained" (cases.roots.retained m k a b) u64,
      ← expect "cloned" (cases.roots.cloned m k a b) u64,
      ← expect "entered" (cases.roots.entered m k a b) (pair boolean u64),
      ← expect "or_inserted" (cases.roots.or_inserted m k a b) u64,
      ← expect "compared" (pure (cases.roots.compared k)) (pair (pair boolean ordering) (pair boolean ordering)),
      ← expect "new_set" (cases.roots.new_set a b) u64,
      ← expect "from_none" (cases.roots.from_none a b) u64,
      ← expect "collected" (cases.roots.collected v a b) u64,
      ← expect "extended" (cases.roots.extended v a b) u64,
      ← expect "set_removed" (cases.roots.set_removed s k a b) u64,
      ← expect "set_popped" (cases.roots.set_popped s k a b) u64,
      ← expect "set_cloned" (cases.roots.set_cloned s k a b) u64,
      ← expect "nested_cloned" (cases.roots.nested_cloned s k a b) u64,
      ← expect "set_compared" (pure (cases.roots.set_compared k)) (pair boolean (pair boolean boolean))]
    let r ← pair u8 (pair u8 boolean)
    let rangeBy ← expect "range_by" (cases.roots.range_by m r) u64
    let lastKept ← expect "last_kept" (cases.roots.last_kept k a b) u64
    let projected ← expect "projected" (pure (cases.roots.projected k)) u64
    let ms ← arr (map u8 u8)
    let clonedRefs ← expect "cloned_refs" (pure (cases.roots.cloned_refs ms)) u64
    pure (checks.flatten ++ rangeBy ++ lastKept ++ projected ++ clonedRefs)
  | 59 =>
    let s ← str; let c ← char; let b ← boolean; let x ← u8; let y ← i64; let z ← i128; let w ← u128
    let shown ← expect "shown" (cases.formats.shown s c b x y z w) str
    let a ← u8; let b ← u8
    let picky ← expect "picky" (cases.formats.picky a b) str
    let long ← expect "long" (cases.formats.long s) str
    let plain ← expect "plain" cases.formats.plain (pair str str)
    let n ← u8
    let checked ← expect "checked" (cases.formats.checked n s) u8
    let labeled ← expect "labeled" (cases.formats.labeled n) str
    let m ← map str u8; let set' ← set str; let lo ← str; let hi ← opt str; let op ← boolean
    let spanned ← expect "spanned" (cases.formats.spanned m set' lo hi op) (pair (arr u8) u64)
    let named ← expect "named" (pure (cases.formats.named m lo)) (pair (opt u8) (pair (opt u8) u64))
    let m ← map u8 u8; let win : cases.formats.Window := { lo := ← u8, hi := ← u8, kinds := ← pair u8 u8 }
    let k ← u8
    let windowed ← expect "windowed" (cases.formats.windowed m win k)
      (pair (arr u8) (pair u64 (pair (opt u8) (opt u8))))
    pure (shown ++ picky ++ long ++ plain ++ checked ++ labeled ++ spanned ++ named ++ windowed)
  | 60 =>
    let x ← shortMade; let y ← shortMade; let n ← u8
    let compared ← expect "short_compared" (cases.short.compared x y n)
      (pair (pair ordering boolean) (pair str (pair boolean (pair ordering boolean))))
    let picked ← expect "short_picked" (cases.short.picked x y)
      (pair (pair boolean boolean) (pair ordering (pair str str)))
    let k ← nat
    let mut keys := #[]
    for _ in [0:k] do keys := keys.push (← shortMade)
    let q ← str; let lo ← str; let hi ← str
    let keyed ← expect "short_keyed" (cases.short.keyed keys q lo hi)
      (pair (pair (opt u8) boolean) (pair boolean (pair (arr u8) u64)))
    let v ← arr u8; let k ← u8
    let mixed ← expect "short_mixed" (cases.short.mixed v k)
      (pair (pair (arr u8) boolean) (pair boolean (pair boolean (pair ordering u64))))
    let by' ← u8
    let keyedMut ← expect "short_keyed_mut" (cases.short.keyed_mut keys q by')
      (pair (pair (opt u8) (opt u8)) (pair (opt u8) (pair boolean u64)))
    let gathered ← expect "short_gathered" (cases.short.gathered v k) (pair (arr u8) (pair (arr u8) (arr u8)))
    let a ← u8; let b ← u8
    let held ← expect "short_held" (pure (cases.short.held a b)) (pair boolean ordering)
    let buf ← arr u8; let start ← u8; let s ← arr u8
    let put ← if h : buf.size = 4 then expect "short_put" (cases.short.put ⟨buf, h⟩ start s) (arr u8)
      else throw "put: not four bytes"
    pure (compared ++ picked ++ keyed ++ mixed ++ keyedMut ++ gathered ++ held ++ put)
  | _ => throw "kind"

def main (args : List String) : IO UInt32 := do
  let lines ← IO.FS.lines (args.headD "cases.txt")
  let mut failed := 0
  let mut checked := 0
  let mut tally : Std.HashMap String Nat := {}
  for (line, i) in lines.toList.zipIdx do
    let ints := (line.splitOn " ").filterMap String.toInt?
    match case.run ints with
    | .error e => IO.eprintln s!"case {i + 1}: {e}"; failed := failed + 1
    | .ok (errs, rest) =>
      checked := checked + 1
      unless rest.isEmpty do IO.eprintln s!"case {i + 1}: trailing input"; failed := failed + 1
      for e in errs do
        if e.startsWith "=" || e.startsWith "+" then
          tally := tally.alter e (some <| ·.getD 0 + 1)
          continue
        if failed < 20 then IO.eprintln s!"case {i + 1}: {e}"
        failed := failed + 1
  let shown := tally.toList.toArray.qsort (·.1 < ·.1)
  IO.println s!"{checked} cases, {failed} mismatches; matched (+ returned, = both panicked): {shown.toList}"
  pure (if failed == 0 then 0 else 1)
