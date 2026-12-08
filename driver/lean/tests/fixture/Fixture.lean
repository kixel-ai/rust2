-- Translated from the `fixture` crate by rust2-lean, with overflow checks on.
import Rust
import FixtureDep
import Kio

set_option linter.unusedVariables false
-- Rust's wide tuples need deeper instance searches than Lean's default.
set_option synthInstance.maxSize 1024

namespace fixture

/-- `Sub` -/
structure Sub where
  opening : (Option UInt8)
  turn : UInt8
deriving Repr, DecidableEq, Inhabited

/-- `Session` -/
structure Session (S : UInt64) where
  subs : (Vector Sub S.toNat)
  out : (Array UInt8)
deriving Repr, DecidableEq, Inhabited

/-- `cases::Cost` -/
structure cases.Cost where
  x0 : UInt64
deriving Repr, DecidableEq, Inhabited

/-- `cases::Record` -/
structure cases.Record where
  x0 : UInt8
deriving Repr, DecidableEq, Inhabited

/-- `cases::cloning::Fresh` -/
structure cases.cloning.Fresh where
  x0 : UInt8
deriving Repr, DecidableEq, Inhabited

/-- `cases::cloning::Kept` -/
structure cases.cloning.Kept (T : Type) where
  x0 : T
deriving Repr, DecidableEq, BEq, Inhabited

/-- `cases::cloning::Checked` -/
structure cases.cloning.Checked where
  x0 : UInt8
deriving Repr, DecidableEq, Inhabited

/-- `cases::cloning::Dropped` -/
structure cases.cloning.Dropped (A : Type) (B : Type) where
  x0 : A
  x1 : B
deriving Repr, DecidableEq, BEq, Inhabited

/-- `cases::cloning::Outer` -/
structure cases.cloning.Outer (T : Type) where
  x0 : (Option T)
deriving Repr, DecidableEq, BEq, Inhabited

/-- `cases::cloning::Tagged` -/
structure cases.cloning.Tagged (T : Type) where
  x0 : UInt8
  x1 : T
deriving Repr, DecidableEq, BEq, Inhabited

/-- `cases::cloning::NotClone` -/
structure cases.cloning.NotClone where
deriving Repr, DecidableEq, Inhabited

/-- `cases::cloning::Marked` -/
structure cases.cloning.Marked where
  x0 : UInt8
deriving Repr, DecidableEq, Inhabited

/-- `cases::cloning::Zeroed` -/
structure cases.cloning.Zeroed where
  x0 : UInt8
deriving Repr, DecidableEq, Inhabited, Ord

/-- `cases::cloning::Again` -/
structure cases.cloning.Again (T : Type) where
  item : T
  left : UInt8
deriving Repr, DecidableEq, BEq, Inhabited

/-- `cases::Plain` -/
structure cases.Plain where
  x0 : UInt8
deriving Repr, DecidableEq, Inhabited

/-- `cases::Wrap` -/
structure cases.Wrap where
  x0 : cases.Plain
deriving Repr, DecidableEq, Inhabited

/-- `cases::M` -/
structure cases.M where
  x0 : UInt8
deriving Repr, DecidableEq, Inhabited

/-- `cases::Pair` -/
structure cases.Pair (A : UInt64) (B : UInt64) where
  x0 : (Vector UInt8 A.toNat)
  x1 : (Vector UInt8 B.toNat)
deriving Repr, DecidableEq, Inhabited

/-- `cases::Rank` -/
structure cases.Rank where
  up : Bool
  low : (Rust.Reverse Int8)
deriving Repr, DecidableEq, Inhabited, Ord

/-- `cases::Severity` -/
inductive cases.Severity where
  | High
  | Low
deriving Repr, DecidableEq, Inhabited

/-- `cases::lenses::Seeded` -/
structure cases.lenses.Seeded where
  x0 : UInt16
deriving Repr, DecidableEq, Inhabited

/-- `cases::Step` -/
inductive cases.Step where
  | Back
  | Ahead (x0 : UInt16)
deriving Repr, DecidableEq, Inhabited

/-- `cases::Ledger` -/
structure cases.Ledger where
  m : (Rust.BTreeMap cases.Rank UInt16)
  s : (Rust.BTreeSet UInt8)
  q : (Rust.VecDeque UInt8)
deriving Repr, BEq, Inhabited

/-- `cases::lenses::Tally` -/
structure cases.lenses.Tally where
  hits : UInt16
  last : UInt8
deriving Repr, DecidableEq, Inhabited

/-- `cases::lenses::Peer` -/
structure cases.lenses.Peer where
  sent : (Rust.BTreeMap UInt8 (Option UInt16))
  answering : Bool
deriving Repr, BEq, Inhabited

/-- `cases::lenses::Book` -/
structure cases.lenses.Book where
  tallies : (Rust.BTreeMap UInt8 cases.lenses.Tally)
  nested : (Rust.BTreeMap UInt8 (Rust.BTreeMap UInt8 UInt16))
  seeds : (Rust.BTreeMap UInt8 cases.lenses.Seeded)
  log : (Option (Array UInt8))
  peers : (Rust.BTreeMap UInt8 cases.lenses.Peer)
deriving Repr, BEq, Inhabited

/-- `cases::lenses::Primed` -/
structure cases.lenses.Primed where
  x0 : UInt8
deriving Repr, DecidableEq, Inhabited

/-- `Int` -/
structure Int' where
  x0 : UInt8
deriving Repr, DecidableEq, Inhabited

/-- `cases::text::Countdown` -/
structure cases.text.Countdown where
  x0 : UInt8
deriving Repr, DecidableEq, Inhabited

/-- `cases::adaptors::Fall` -/
structure cases.adaptors.Fall where
  left : UInt16
  step : UInt8
deriving Repr, DecidableEq, Inhabited

/-- `cases::adaptors::Kept` -/
structure cases.adaptors.Kept where
  x0 : UInt8
deriving Repr, DecidableEq, Inhabited

/-- `cases::calls::Held` -/
structure cases.calls.Held where
  n : UInt8
  seen : (Array UInt8)
deriving Repr, DecidableEq, Inhabited

/-- `cases::calls::Wrap` -/
structure cases.calls.Wrap (T : Type) where
  x0 : T
deriving Repr, DecidableEq, BEq, Inhabited

/-- `cases::scans::Split` -/
structure cases.scans.Split where
  rest : (Option String)
deriving Repr, DecidableEq, Inhabited

/-- `cases::roots::Rooted` -/
structure cases.roots.Rooted where
  m : (Rust.BTreeMap UInt8 UInt8)
deriving Repr, BEq, Inhabited, Ord

/-- `cases::roots::Projected` -/
structure cases.roots.Projected where
  m : (Rust.BTreeMap UInt8 UInt8)
deriving Repr, BEq, Inhabited

/-- `cases::formats::Count` -/
structure cases.formats.Count where
  x0 : UInt8
deriving Repr, DecidableEq, Inhabited

/-- `cases::formats::Picky` -/
structure cases.formats.Picky where
  x0 : UInt8
deriving Repr, DecidableEq, Inhabited

/-- `cases::formats::Wrap` -/
structure cases.formats.Wrap where
  x0 : cases.formats.Picky
deriving Repr, DecidableEq, Inhabited

/-- `cases::formats::Span` -/
structure cases.formats.Span where
  lo : String
  hi : (Option String)
  «open» : Bool
deriving Repr, DecidableEq, Inhabited

/-- `cases::formats::Window` -/
structure cases.formats.Window where
  lo : UInt8
  hi : UInt8
  kinds : (UInt8 × UInt8)
deriving Repr, DecidableEq, Inhabited

/-- `cases::short::Span` -/
structure cases.short.Span where
  lo : String
  hi : String
deriving Repr, DecidableEq, Inhabited

/-- `cases::short::Rev` -/
structure cases.short.Rev where
  x0 : UInt8
deriving Repr, Inhabited

/-- `cases::short::Id` -/
structure cases.short.Id' where
  x0 : UInt8
deriving Repr, Inhabited

/-- `cases::short::Wrapped` -/
structure cases.short.Wrapped where
  x0 : cases.short.Rev
deriving Repr, Inhabited

/-- `sorted::Gathered` -/
structure sorted.Gathered where
  x0 : UInt8
deriving Repr, Inhabited

/-- `sorted::Extended` -/
structure sorted.Extended where
  x0 : UInt8
deriving Repr, Inhabited

/-- `sorted::Made` -/
structure sorted.Made where
  x0 : UInt8
deriving Repr, Inhabited

/-- `cases::short::Buf` -/
structure cases.short.Buf (N : UInt64) where
  x0 : (Vector UInt8 N.toNat)
deriving Repr, DecidableEq, Inhabited

/-- `sorted::Low` -/
structure sorted.Low where
  x0 : UInt8
deriving Repr, Inhabited

/-- `sorted::Holder` -/
structure sorted.Holder where
  x0 : sorted.Low
deriving Repr, Inhabited

/-- `cases::cloning::Renew` -/
class cases.cloning.Renew (Self : Type) where
  renew : Self → Rust.M Self

/-- `cases::cloning::Read` -/
class cases.cloning.Read (Self : Type) where
  id' : Self → Rust.M UInt8

structure cases.cloning.Read.Dyn' where
  id' : (Unit → Rust.M UInt8)
  deriving Inhabited

/-- `cases::cloning::Plus` -/
class cases.cloning.Plus (Self : Type) where
  plus : Self → UInt8 → Rust.M UInt8

/-- `cases::cloning::Dup` -/
class cases.cloning.Dup (Self : Type) where
  dup : Self → Rust.M Self

/-- `cases::Weight` -/
class cases.Weight (Self : Type) where
  weight : Self → Rust.M UInt8

/-- `cases::Repr` -/
class cases.Repr' (Self : Type) where
  repr : Self → Rust.M UInt8
  half : Self → Rust.M UInt8
  «match» : Self → Rust.M UInt8
  plain : Self → Rust.M Bool

def Session.opening {S : UInt64} (self : (Session S)) (s : UInt64) : Rust.M UInt8 := do
  unless s < S do throw s!"index out of bounds: the len is {S} but the index is {s}"
  match self.subs[s.toNat]!.opening with
  | some k =>
    return k
  | none =>
    return (0 : UInt8)

def Session.turns_loop {S : UInt64} (self : (Session S)) (total : UInt16) (s : UInt64) : Rust.M UInt16 := do
  let mut total := total
  let mut s := s
  if s < S then
    let t10 := s
    unless t10 < S do throw s!"index out of bounds: the len is {S} but the index is {t10}"
    let t8 := self.subs[t10.toNat]!.turn.toUInt16
    total := (← total +? t8)
    s := (← s +? 1)
    return (← Session.turns_loop (S := S) self total s)
  else
    return (total)
partial_fixpoint

def Session.turns {S : UInt64} (self : (Session S)) : Rust.M UInt16 := do
  let total : UInt16 := 0
  let s : UInt64 := 0
  let r ← Session.turns_loop (S := S) self total s
  return r

def Session.same {S : UInt64} (self : (Session S)) (s : UInt64) (t : UInt64) : Rust.M Bool := do
  unless s < S do throw s!"index out of bounds: the len is {S} but the index is {s}"
  unless t < S do throw s!"index out of bounds: the len is {S} but the index is {t}"
  return decide (self.subs[s.toNat]!.opening = self.subs[t.toNat]!.opening)

def Session.next {S : UInt64} (self : (Session S)) (s : UInt64) : Rust.M (Option UInt8) := do
  unless s < S do throw s!"index out of bounds: the len is {S} but the index is {s}"
  let t4 := Rust.branch self.subs[s.toNat]!.opening
  match t4 with
  | .Continue val =>
    let k := val
    return Rust.checkedAdd k (1 : UInt8)
  | .Break t4_01 =>
    return (none : (Option UInt8))

def Session.step {S : UInt64} (self : (Session S)) (s : UInt64) : Rust.M (Bool × (Session S)) := do
  let mut self := self
  let len := UInt64.ofNat self.out.size
  unless s < S do throw s!"index out of bounds: the len is {S} but the index is {s}"
  self := { self with out := self.out.push self.subs[s.toNat]!.turn }
  unless s < S do throw s!"index out of bounds: the len is {S} but the index is {s}"
  if self.subs[s.toNat]!.opening.isNone then
    self := { self with out := self.out.extract 0 len.toNat }
    return (false, self)
  else
    unless s < S do throw s!"index out of bounds: the len is {S} but the index is {s}"
    self := { self with subs := self.subs.set! s.toNat { self.subs[s.toNat]! with turn := (← self.subs[s.toNat]!.turn +? 1) } }
    return (true, self)

def cases.Cost.value (self : cases.Cost) : UInt64 :=
  self.x0

def cases.Cost.x0' (self : cases.Cost) : UInt64 :=
  self.x0

def cases.dup (c : cases.Cost) : cases.Cost :=
  c

def cases.dup_ref (r : cases.Record) : cases.Record := Id.run do
  let t4 := r
  let t2 := t4
  return t2

def cases.set (x : UInt8) : UInt8 := Id.run do
  let mut x := x
  x := (42 : UInt8)
  return x

def cases.snapshot_borrow (x : UInt8) : (UInt8 × UInt8) := Id.run do
  let mut x := x
  let r := cases.set x
  let t2 := x
  x := r
  return (t2, x)

def cases.temp_borrow (x : UInt8) : UInt8 := Id.run do
  let mut t5 := x
  let r := cases.set t5
  t5 := r
  return x

def cases.clone_bytes (v : (Array UInt8)) : (Array UInt8) :=
  v

def cases.dup_generic {T : Type} [Inhabited T] [rustClone'0 : Rust.Clone T] (t : T) : Rust.M T := do
  return (← (@Rust.Clone.clone _ rustClone'0) t)

def cases.dup_pair (x : UInt8) : Rust.M (UInt8 × UInt8) := do
  let t4 := x
  let t7 := x
  let t2 := (← cases.dup_generic (rustClone'0 := ⟨pure⟩) t4)
  return (t2, (← cases.dup_generic (rustClone'0 := ⟨pure⟩) t7))

def cases.cloning.Fresh.Clone.clone (self : cases.cloning.Fresh) : cases.cloning.Fresh :=
  ({ x0 := (0 : UInt8) } : cases.cloning.Fresh)

def cases.cloning.Kept.Renew.renew {T : Type} [Inhabited T] [rustClone'0 : Rust.Clone T] (self : (cases.cloning.Kept T)) : Rust.M (cases.cloning.Kept T) := do
  let t4 := self.x0
  return ({ x0 := (← cases.dup_generic (rustClone'0 := rustClone'0) t4) } : (cases.cloning.Kept T))

def cases.cloning.renew_of {G : Type} [Inhabited G] [rustTrait'0'0 : cases.cloning.Renew G] (g : G) : Rust.M G := do
  return (← cases.cloning.Renew.renew g)

def cases.cloning.trait_clone (x : UInt8) : Rust.M UInt8 := do
  let t4 := ({ x0 := ({ x0 := x } : cases.cloning.Fresh) } : (cases.cloning.Kept cases.cloning.Fresh))
  let t2 := (← cases.cloning.renew_of (rustTrait'0'0 := { renew := cases.cloning.Kept.Renew.renew (rustClone'0 := ⟨(fun x'0 => pure (cases.cloning.Fresh.Clone.clone x'0))⟩) }) t4)
  return t2.x0.x0

def cases.cloning.constant_clone (x : UInt8) : Rust.M UInt8 := do
  let t4 := ({ x0 := x } : cases.cloning.Fresh)
  let t2 := (← (cases.dup_generic (rustClone'0 := ⟨(fun x'0 => pure (cases.cloning.Fresh.Clone.clone x'0))⟩)) t4)
  return t2.x0

def cases.cloning.Fresh.Read.id' (self : cases.cloning.Fresh) : UInt8 :=
  self.x0

def cases.cloning.Kept.Read.id' {T : Type} [Inhabited T] [rustTrait'0'0 : cases.cloning.Read T] [rustClone'0 : Rust.Clone T] (self : (cases.cloning.Kept T)) : Rust.M UInt8 := do
  let t5 := self.x0
  return (← cases.cloning.Read.id' (← cases.dup_generic (rustClone'0 := rustClone'0) t5))

def cases.cloning.read (obj : cases.cloning.Read.Dyn') : Rust.M UInt8 := do
  return (← obj.id' ())

def cases.cloning.dyn_clone (x : UInt8) : Rust.M UInt8 := do
  let t4 := ({ x0 := ({ x0 := x } : cases.cloning.Fresh) } : (cases.cloning.Kept cases.cloning.Fresh))
  return (← cases.cloning.read ((let obj' := t4; ({ id' := fun _ => (cases.cloning.Kept.Read.id' (rustTrait'0'0 := { id' := fun x'0 => pure (cases.cloning.Fresh.Read.id' x'0) }) (rustClone'0 := ⟨(fun x'0 => pure (cases.cloning.Fresh.Clone.clone x'0))⟩)) obj'  } : cases.cloning.Read.Dyn'))))

def cases.cloning.Fresh.Plus.plus (self : cases.cloning.Fresh) («by» : UInt8) : Rust.M UInt8 := do
  return (← self.x0 +? «by»)

def cases.cloning.Kept.Plus.plus {T : Type} [Inhabited T] [rustTrait'0'0 : cases.cloning.Plus T] [rustClone'0 : Rust.Clone T] (self : (cases.cloning.Kept T)) («by» : UInt8) : Rust.M UInt8 := do
  let t6 := self.x0
  return (← cases.cloning.Plus.plus (← cases.dup_generic (rustClone'0 := rustClone'0) t6) «by»)

def cases.cloning.plus_of {G : Type} [Inhabited G] [rustTrait'0'0 : cases.cloning.Plus G] (g : G) («by» : UInt8) : Rust.M UInt8 := do
  let t5 := «by»
  return (← cases.cloning.Plus.plus g t5)

def cases.cloning.bound_lifetimes (x : UInt8) (y : UInt8) : Rust.M UInt8 := do
  let t5 := ({ x0 := ({ x0 := x } : cases.cloning.Fresh) } : (cases.cloning.Kept cases.cloning.Fresh))
  let t3 := (← cases.cloning.plus_of (rustTrait'0'0 := { plus := cases.cloning.Kept.Plus.plus (rustTrait'0'0 := { plus := cases.cloning.Fresh.Plus.plus }) (rustClone'0 := ⟨(fun x'0 => pure (cases.cloning.Fresh.Clone.clone x'0))⟩) }) t5 y)
  let t12 := ({ x0 := x } : cases.cloning.Fresh)
  let t10 := (← cases.cloning.plus_of (rustTrait'0'0 := { plus := cases.cloning.Fresh.Plus.plus }) t12 y)
  return (← t3 +? t10)

def cases.cloning.arc_clone (x : UInt8) : Rust.M UInt8 := do
  let obj := (let obj' := ({ x0 := ({ x0 := x } : cases.cloning.Fresh) } : (cases.cloning.Kept cases.cloning.Fresh)); ({ id' := fun _ => (cases.cloning.Kept.Read.id' (rustTrait'0'0 := { id' := fun x'0 => pure (cases.cloning.Fresh.Read.id' x'0) }) (rustClone'0 := ⟨(fun x'0 => pure (cases.cloning.Fresh.Clone.clone x'0))⟩)) obj'  } : cases.cloning.Read.Dyn'))
  let t8 := obj
  return (← t8.id' ())

def cases.cloning.Checked.Clone.clone (self : cases.cloning.Checked) : Rust.M cases.cloning.Checked := do
  let t3 := self.x0
  return ({ x0 := (← t3 +? 1) } : cases.cloning.Checked)

def cases.cloning.Dropped.Drop.drop {B : Type} [Inhabited B] {A : Type} [Inhabited A] [rustClone'1 : Rust.Clone B] (self : (cases.cloning.Dropped A B)) : Rust.M (cases.cloning.Dropped A B) := do
  let t4 := self.x1
  let t2 := (← cases.dup_generic (rustClone'0 := rustClone'1) t4)
  return self

def cases.cloning.drop_clone (x : UInt8) : Rust.M UInt8 := do
  let input := ({ x0 := x } : cases.cloning.Checked)
  let t10 := ()
  let t6 := t10
  let t9 := input
  let _dropped := ({ x0 := t6, x1 := t9 } : (cases.cloning.Dropped Unit cases.cloning.Checked))
  let ret := input.x0
  let dropped := (← cases.cloning.Dropped.Drop.drop (rustClone'1 := ⟨(cases.cloning.Checked.Clone.clone)⟩) _dropped)
  return ret

def cases.cloning.via_closure.closure0 {T : Type} [Inhabited T] [rustClone'0 : Rust.Clone T] (arg1 : T) : Rust.M T := do
  let t3 := arg1
  return (← cases.dup_generic (rustClone'0 := rustClone'0) t3)

def cases.cloning.via_closure {T : Type} [Inhabited T] [rustClone'0 : Rust.Clone T] (x : T) : Rust.M T := do
  let f := x
  return (← cases.cloning.via_closure.closure0 (T := T) (rustClone'0 := rustClone'0) f)

def cases.cloning.derived_clone.closure0 (arg1 : Unit) (fresh : cases.cloning.Fresh) : UInt8 :=
  fresh.x0

def cases.cloning.Outer.Clone.clone {T : Type} [Inhabited T] [rustClone'0 : Rust.Clone T] (self : (cases.cloning.Outer T)) : Rust.M (cases.cloning.Outer T) := do
  let t4 := self.x0
  return ({ x0 := (← (Option.mapM (@Rust.Clone.clone _ rustClone'0)) t4) } : (cases.cloning.Outer T))

def cases.cloning.derived_clone (x : UInt8) : Rust.M (Option UInt8) := do
  let t5 := ({ x0 := (some ({ x0 := x } : cases.cloning.Fresh) : (Option cases.cloning.Fresh)) } : (cases.cloning.Outer cases.cloning.Fresh))
  let t3 := (← cases.cloning.via_closure (rustClone'0 := ⟨(cases.cloning.Outer.Clone.clone (rustClone'0 := ⟨(fun x'0 => pure (cases.cloning.Fresh.Clone.clone x'0))⟩))⟩) t5)
  return t3.x0.map (cases.cloning.derived_clone.closure0 ())

def cases.cloning.Tagged.Clone.clone (self : (cases.cloning.Tagged cases.cloning.NotClone)) : (cases.cloning.Tagged cases.cloning.NotClone) :=
  ({ x0 := (0 : UInt8), x1 := self.x1 } : (cases.cloning.Tagged cases.cloning.NotClone))

def cases.cloning.selected_clone (x : UInt8) : Rust.M UInt8 := do
  let t4 := ({ x0 := x, x1 := ({} : cases.cloning.NotClone) } : (cases.cloning.Tagged cases.cloning.NotClone))
  let t2 := (← cases.dup_generic (rustClone'0 := ⟨(fun x'0 => pure (cases.cloning.Tagged.Clone.clone x'0))⟩) t4)
  return t2.x0

def cases.cloning.Marked.Clone.clone (self : cases.cloning.Marked) : cases.cloning.Marked :=
  ({ x0 := self.x0 ^^^ 1 } : cases.cloning.Marked)

def cases.cloning.marked_clone (x : UInt8) : Rust.M UInt8 := do
  let t4 := ({ x0 := x } : cases.cloning.Marked)
  let t2 := (← cases.dup_generic (rustClone'0 := ⟨(fun x'0 => pure (cases.cloning.Marked.Clone.clone x'0))⟩) t4)
  return t2.x0

def cases.cloning.lazy_clone.closure0 (arg1 : Unit) (c : cases.cloning.Checked) : Bool :=
  decide (c.x0 = 1)

def cases.cloning.lazy_clone (x : UInt8) (y : UInt8) : Rust.M Bool := do
  let t4 := Rust.lazyMap (cases.cloning.Checked.Clone.clone) (Rust.lazy ((#v[({ x0 := x } : cases.cloning.Checked), ({ x0 := y } : cases.cloning.Checked)].toArray).toList))
  return (← Rust.lazyAny (pure ∘ (cases.cloning.lazy_clone.closure0 ())) t4)

def cases.cloning.flat_clone.closure0.closure0 (arg1 : Unit) (inner : cases.cloning.Checked) : Rust.M cases.cloning.Checked := do
  return (← cases.cloning.Checked.Clone.clone inner)

def cases.cloning.flat_clone.closure0 (arg1 : Unit) (c : cases.cloning.Checked) : (List (Rust.Lazy cases.cloning.Checked)) :=
  Rust.lazyMap (cases.cloning.flat_clone.closure0.closure0 ()) (Rust.lazy (#v[c, ({ x0 := (255 : UInt8) } : cases.cloning.Checked)].toList))

def cases.cloning.flat_clone.closure1 (arg1 : Unit) (c : cases.cloning.Checked) : Bool :=
  decide (c.x0 = 2)

def cases.cloning.flat_clone (x : UInt8) : Rust.M Bool := do
  let t3 := Rust.Iter.flatMap (fun a' => Rust.Iter.ofLazy <$> (pure ∘ (cases.cloning.flat_clone.closure0 ())) a') (Rust.Iter.ofLazy (Rust.lazyMap (cases.cloning.Checked.Clone.clone) (Rust.lazy ((#v[({ x0 := x } : cases.cloning.Checked), ({ x0 := (255 : UInt8) } : cases.cloning.Checked)].toArray).toList))))
  return (← Rust.Iter.any (pure ∘ (cases.cloning.flat_clone.closure1 ())) t3)

def cases.cloning.map_clone.closure0 (arg1 : Unit) (fresh : cases.cloning.Fresh) : UInt8 :=
  fresh.x0

def cases.cloning.map_clone (x : UInt8) : Rust.M (Option UInt8) := do
  let mut original := (Rust.BTreeMap.empty : (Rust.BTreeMap Int32 cases.cloning.Fresh))
  let r := Rust.BTreeMap.insert original (1 : Int32) ({ x0 := x } : cases.cloning.Fresh)
  original := r.1
  let t11 := original
  let t16 : Int32 := 1
  let t13 := t16
  let arg := (← cases.dup_generic (rustClone'0 := ⟨(Rust.BTreeMap.cloneValues (fun x'0 => pure (cases.cloning.Fresh.Clone.clone x'0)))⟩) t11).get t13
  return arg.map (cases.cloning.map_clone.closure0 ())

def cases.cloning.Dup.dup' {Self : Type} [Inhabited Self] [rustTrait'0'0 : cases.cloning.Dup Self] [rustClone'0 : Rust.Clone Self] (self : Self) : Rust.M Self := do
  return (← (@Rust.Clone.clone _ rustClone'0) self)

def cases.cloning.Fresh.Dup.dup (self : cases.cloning.Fresh) : cases.cloning.Fresh :=
  ({ x0 := self.x0 ^^^ 1 } : cases.cloning.Fresh)

def cases.cloning.dup_of {X : Type} [Inhabited X] [rustTrait'0'0 : cases.cloning.Dup X] (x : X) : Rust.M X := do
  return (← cases.cloning.Dup.dup x)

def cases.cloning.bound_dup (x : UInt8) : Rust.M UInt8 := do
  let t4 := ({ x0 := x } : cases.cloning.Fresh)
  let t2 := (← cases.cloning.dup_of (rustTrait'0'0 := { dup := fun x'0 => pure (cases.cloning.Fresh.Dup.dup x'0) }) t4)
  return t2.x0

def cases.cloning.Zeroed.Clone.clone (self : cases.cloning.Zeroed) : cases.cloning.Zeroed :=
  ({ x0 := (0 : UInt8) } : cases.cloning.Zeroed)

def cases.cloning.extend_copy (v : (Array cases.cloning.Zeroed)) (s : (Array cases.cloning.Zeroed)) : Rust.M (Array cases.cloning.Zeroed) := do
  let mut v := v
  v := v ++ (← Array.mapM (fun x'0 => pure (cases.cloning.Zeroed.Clone.clone x'0)) s)
  return v

def cases.cloning.extend_refs (v : (Array cases.cloning.Zeroed)) (z : cases.cloning.Zeroed) : Rust.M (Array cases.cloning.Zeroed) := do
  let mut v := v
  v := v ++ (← Rust.run (Rust.lazyMap (fun x'0 => pure (cases.cloning.Zeroed.Clone.clone x'0)) (Rust.lazy [z]))).toArray
  return v

def cases.cloning.Again.Iterator.next {T : Type} [Inhabited T] [rustClone'0 : Rust.Clone T] (self : (cases.cloning.Again T)) : Rust.M ((Option T) × (cases.cloning.Again T)) := do
  let mut self := self
  let t3 := Rust.branch (Rust.checkedSub self.left (1 : UInt8))
  match t3 with
  | .Continue val =>
    self := { self with left := val }
    return ((some (← (@Rust.Clone.clone _ rustClone'0) self.item) : (Option T)), self)
  | .Break t3_01 =>
    return ((none : (Option T)), self)

def cases.cloning.again_reset (r : cases.cloning.Fresh) : Rust.M (Array cases.cloning.Fresh) := do
  return (← Rust.Iter.items (Rust.Iter.mk ({ item := r, left := (2 : UInt8) } : (cases.cloning.Again cases.cloning.Fresh)) (cases.cloning.Again.Iterator.next (rustClone'0 := ⟨(fun x'0 => pure (cases.cloning.Fresh.Clone.clone x'0))⟩)))).toArray

def cases.cloning.flat_lazy.closure0 (arg1 : Unit) (arg2 : UInt8) : Rust.M UInt8 := do
  let b := arg2
  return (← b +? 1)

def cases.cloning.flat_lazy.closure1.closure0 (arg1 : UInt8) (arg2 : UInt8) : Rust.M UInt8 := do
  let c := arg2
  let t4 := arg1
  unless ¬(c = 0) do throw "attempt to divide by zero"
  return t4 / c

def cases.cloning.flat_lazy.closure1 (arg1 : (Array UInt8)) (b : UInt8) : (List (Rust.Lazy UInt8)) := Id.run do
  let t6 := arg1
  return Rust.lazyMap (cases.cloning.flat_lazy.closure1.closure0 b) (Rust.lazy (t6.toList))

def cases.cloning.flat_lazy (v : (Array UInt8)) (w : (Array UInt8)) : Rust.M UInt64 := do
  return (← Rust.Iter.fold (fun n _ => pure (n + 1)) (0 : UInt64) (Rust.Iter.flatMap (fun a' => Rust.Iter.ofLazy <$> (pure ∘ (cases.cloning.flat_lazy.closure1 w)) a') (Rust.Iter.ofLazy (Rust.lazyMap (cases.cloning.flat_lazy.closure0 ()) (Rust.lazy (v.toList))))))

def cases.cloning.maker.closure0 {T : Type} [Inhabited T] [rustClone'0 : Rust.Clone T] (arg1 : (Array T)) : (List (Rust.Lazy T)) := Id.run do
  let t4 := arg1
  return Rust.lazyMap (@Rust.Clone.clone _ rustClone'0) (Rust.lazy (t4.toList))

def cases.cloning.maker {T : Type} [Inhabited T] (v : (Array T)) : (Option (Array T)) :=
  (some v : (Option (Array T)))

def cases.cloning.made (v : (Array UInt8)) : Bool :=
  (cases.cloning.maker v).isSome

def cases.cloning.extend_set (z : cases.cloning.Zeroed) : Rust.M (Option cases.cloning.Zeroed) := do
  let mut set := (Rust.BTreeSet.empty : (Rust.BTreeSet cases.cloning.Zeroed))
  set := set.extend (← Rust.run (Rust.lazyMap (fun x'0 => pure (cases.cloning.Zeroed.Clone.clone x'0)) (Rust.lazy [z])))
  let r := Rust.BTreeSet.popFirst set
  set := r.1
  return r.2

def cases.then_unwrap (b : Bool) (o : (Option UInt8)) : Rust.M (Option UInt8) := do
  return (if b then some · else none) (← Rust.expect o "called `Option::unwrap()` on a `None` value")

def cases.clone_pairs (v : (Array ((Option UInt8) × (Option UInt8)))) : (Array ((Option UInt8) × (Option UInt8))) :=
  v

def cases.Plain.Clone.clone (self : cases.Plain) : cases.Plain :=
  self

def cases.dup_wrap (w : cases.Wrap) : cases.Wrap :=
  w

def cases.snapshot (x : UInt8) : (UInt8 × UInt8) := Id.run do
  let mut x := x
  let t2 := x
  x := (42 : UInt8)
  return (t2, x)

def cases.M.step (self : cases.M) : UInt8 :=
  self.x0

def cases.M.Machine.step (self : cases.M) : UInt8 := Id.run do
  if self.x0 = 0 then
    return (1 : UInt8)
  else
    return (0 : UInt8)

def cases.both (m : cases.M) : (UInt8 × UInt8) :=
  (m.step, cases.M.Machine.step m)

def cases.Pair.Machine.step {A : UInt64} {B : UInt64} (self : (cases.Pair A B)) : UInt8 :=
  (0 : UInt8)

def cases.pair_step (p : (cases.Pair 2 3)) : UInt8 :=
  cases.Pair.Machine.step p

def cases.wait_loop  : Rust.M Empty := do
  return (← cases.wait_loop)
partial_fixpoint

def cases.wait : Rust.M UInt8 := do
  let r ← cases.wait_loop
  return (Empty.elim r)

def cases.shifted.closure0 (arg1 : UInt8) (y : UInt8) : Rust.M UInt8 := do
  let t5 := arg1
  return (← y +? t5)

def cases.shifted (v : (Array UInt8)) (x : UInt8) : Rust.M (Array UInt8) := do
  return (← Rust.run (Rust.lazyMap (cases.shifted.closure0 x) (Rust.lazy (v.toList)))).toArray

def cases.reaches.closure0 (arg1 : UInt8) (y : UInt8) : Rust.M UInt8 := do
  let t5 := arg1
  return (← y +? t5)

def cases.reaches.closure1 (arg1 : Unit) (y : UInt8) : Bool :=
  decide (y = 0)

def cases.reaches (v : (Array UInt8)) (x : UInt8) : Rust.M Bool := do
  let t4 := Rust.lazyMap (cases.reaches.closure0 x) (Rust.lazy (v.toList))
  return (← Rust.lazyAny (pure ∘ (cases.reaches.closure1 ())) t4)

def cases.rising.closure0 (arg1 : Unit) (arg2 : (UInt64 × UInt8)) : Bool := Id.run do
  let i := arg2.1
  let y := arg2.2
  return decide (i ≤ (y.toUInt64))

def cases.rising (a : (Array UInt8)) (b : (Array UInt8)) : Bool := Id.run do
  let t4 := Rust.enumerate ((a.toList) ++ (b.toList))
  return t4.all (cases.rising.closure0 ())

def cases.pair_sums.closure0 (arg1 : Unit) (w : (Array UInt8)) : Rust.M UInt16 := do
  let t5 : UInt64 := 0
  let t6 := UInt64.ofNat w.size
  unless t5 < t6 do throw s!"index out of bounds: the len is {t6} but the index is {t5}"
  let t3 := w[t5.toNat]!.toUInt16
  let t10 : UInt64 := 1
  let t11 := UInt64.ofNat w.size
  unless t10 < t11 do throw s!"index out of bounds: the len is {t11} but the index is {t10}"
  let t8 := w[t10.toNat]!.toUInt16
  return (← t3 +? t8)

def cases.pair_sums (v : (Array UInt8)) : Rust.M (Array UInt16) := do
  return (← Rust.run (Rust.lazyMap (cases.pair_sums.closure0 ()) (Rust.lazy (← Rust.windows v (2 : UInt64))))).toArray

def cases.ends.closure0 (arg1 : Unit) (f : UInt8) : (UInt8 × UInt8 × UInt8) :=
  (f, f, f)

def cases.ends (v : (Array UInt8)) : (Option (UInt8 × UInt8 × UInt8)) := Id.run do
  let t3 := UInt64.ofNat v.size
  if t3 ≥ 2 then
    let first := v[(0 : UInt64).toNat]!
    let last := v[v.size - 1]!
    let t13 := Rust.branch (v.back?)
    let t9 := first
    let t10 := last
    match t13 with
    | .Continue val =>
      return (some (t9, t10, val) : (Option (UInt8 × UInt8 × UInt8)))
    | .Break t13_01 =>
      return (none : (Option (UInt8 × UInt8 × UInt8)))
  else
    return (v[0]?).map (cases.ends.closure0 ())

def cases.ranges (v : (Array UInt8)) (n : UInt64) : Rust.M (UInt64 × UInt64 × UInt64 × UInt64) := do
  let t5 := (← Rust.sliceTo v n)
  let t11 := (← Rust.sliceFrom v n)
  let t17 := (← Rust.slice v ((1 : UInt64), n).1 ((1 : UInt64), n).2)
  let t23 := v
  return (UInt64.ofNat t5.size, UInt64.ofNat t11.size, UInt64.ofNat t17.size, UInt64.ofNat t23.size)

def cases.must (o : (Option UInt8)) : Rust.M UInt8 := do
  let t4 := "no \"value\"\n"
  return (← Rust.expect o t4)

def cases.saturating (a : UInt8) (b : UInt8) : (UInt8 × UInt8) :=
  (Rust.saturatingAdd a b, Rust.saturatingSub a b)

def cases.widen (a : UInt8) (b : Bool) : (UInt32 × UInt8) :=
  (Rust.cast UInt32 a, if b then (1 : UInt8) else 0)

def cases.options.closure0 (arg1 : Unit) (x : UInt8) : Bool :=
  decide (x > 1)

def cases.options.closure1 (arg1 : Unit) (x : UInt8) : Rust.M UInt16 := do
  let t3 := x.toUInt16
  return (← t3 *? 2)

def cases.options (o : (Option UInt8)) (b : Bool) : Rust.M (Bool × (Option UInt16) × UInt8 × (Option UInt8)) := do
  return (Option.any (cases.options.closure0 ()) o, (← Rust.mapM o (cases.options.closure1 ())), o.getD (7 : UInt8), if b then some (3 : UInt8) else none)

def cases.ranked (r : cases.Rank) : (Bool × (Rust.Reverse Int8)) :=
  (r.up, r.low)

def cases.shared (v : (Array UInt8)) : (Array UInt8) := Id.run do
  let a := (v.toList).toArray
  let t12 := a
  let t10 := t12
  return (t10.toList).toArray

def cases.lookups (m : (Rust.BTreeMap cases.Rank UInt16)) (s : (Rust.BTreeSet UInt8)) (r : cases.Rank) (k : UInt8) : ((Option UInt16) × Bool × Bool × UInt64 × Bool) := Id.run do
  let t9 := r
  let t13 := r
  let t17 := k
  return (m.get t9, m.containsKey t13, s.contains t17, s.len, m.entries.isEmpty)

def cases.severities (s : (Rust.BTreeSet cases.Severity)) : UInt64 :=
  s.len

def cases.heavier {W : Type} [Inhabited W] [rustTrait'0'0 : cases.Weight W] (a : W) (b : W) : Rust.M Bool := do
  let t3 := (← cases.Weight.weight a)
  return decide (t3 > (← cases.Weight.weight b))

def cases.Repr'.half' {Self : Type} [Inhabited Self] [rustTrait'0'0 : cases.Repr' Self] (self : Self) : Rust.M UInt8 := do
  let t2 := (← cases.Repr'.repr self)
  unless ¬((2 : UInt8) = (0 : UInt8)) do throw "attempt to divide by zero"
  return t2 / 2

def cases.Repr'.«match'» {Self : Type} [Inhabited Self] [rustTrait'0'0 : cases.Repr' Self] (self : Self) : Rust.M UInt8 := do
  return (← cases.Repr'.repr self)

def cases.Repr'.plain' {Self : Type} [Inhabited Self] [rustTrait'0'0 : cases.Repr' Self] (self : Self) : Bool :=
  true

def cases.halved {R : Type} [Inhabited R] [rustTrait'0'0 : cases.Repr' R] (r : R) : Rust.M UInt8 := do
  let t2 := (← cases.Repr'.half r)
  unless ¬((2 : UInt8) = (0 : UInt8)) do throw "attempt to divide by zero"
  return t2 / 2

def cases.plainly {R : Type} [Inhabited R] [rustTrait'0'0 : cases.Repr' R] (r : R) : Rust.M Bool := do
  return (← cases.Repr'.plain r)

def cases.spans (ms : UInt64) (ns : UInt64) (s : UInt64) : (Rust.Duration × Rust.Duration × Rust.Duration × Rust.Duration × Rust.Duration × Rust.Duration) :=
  (Rust.Duration.fromMillis ms, Rust.Duration.fromNanos ns, Rust.Duration.fromSecs s, (⟨0, 0⟩ : Rust.Duration), (⟨18446744073709551615, 999999999⟩ : Rust.Duration), (⟨1, 500000000⟩ : Rust.Duration))

def cases.sums (a : Rust.Duration) (b : Rust.Duration) (k : UInt32) : ((Option Rust.Duration) × (Option Rust.Duration) × (Option Rust.Duration) × Rust.Duration × Rust.Duration × Rust.Duration) :=
  (Rust.Duration.checkedAdd a b, Rust.Duration.checkedSub a b, Rust.Duration.checkedMul a k, Rust.Duration.saturatingAdd a b, Rust.Duration.saturatingSub a b, Rust.Duration.saturatingMul a k)

def cases.compared (a : Rust.Duration) (b : Rust.Duration) (p : (UInt8 × cases.Rank)) (q : (UInt8 × cases.Rank)) : (Bool × Bool × Bool × Bool × Rust.Duration × Rust.Duration × Ordering × Bool × Bool) := Id.run do
  let t26 := b
  return (decide (compare a b = .lt), decide (compare a b ≠ .gt), decide (compare a b = .gt), decide (compare a b ≠ .lt), Rust.ordMax a b, Rust.ordMin a b, compare a t26, decide (compare p q = .lt), decide (compare p q ≠ .lt))

def cases.ticks (i : _root_.kio.clock.instant.Instant) (d : Rust.Duration) (j : UInt64) : ((Option UInt64) × UInt64 × Rust.Duration × UInt64) := Id.run do
  let t := _root_.fixture_dep.Ticks.of i
  let u := _root_.fixture_dep.Ticks.of ({ x0 := j } : _root_.kio.clock.instant.Instant)
  return ((t.checked_add d).map (_root_.fixture_dep.Ticks.get), _root_.fixture_dep.Ticks.get (t.saturating_add d), t.since u, _root_.fixture_dep.Ticks.get (_root_.fixture_dep.larger t u))

def elsewhere.doubled (x : UInt16) : Rust.M UInt16 := do
  return (← x *? 2)

def cases.passed (o : (Option UInt16)) (n : (Option UInt64)) : Rust.M ((Option cases.lenses.Seeded) × (Option Rust.Duration) × (Option (Option UInt16)) × (Option (Except UInt8 UInt16)) × (Option cases.Step) × (Option UInt16)) := do
  return (o.map cases.lenses.Seeded.mk, n.map Rust.Duration.fromNanos, o.map some, o.map Except.ok, o.map cases.Step.Ahead, (← Rust.mapM o (elsewhere.doubled)))

def cases.nanos (d : Rust.Duration) : (Rust.UInt128 × Rust.UInt128 × Rust.UInt128) :=
  (Rust.Duration.asNanos d, Rust.Duration.asMicros d, Rust.Duration.asMillis d)

def cases.wide_bits (a : Rust.UInt128) (b : Rust.UInt128) (s : UInt32) : Rust.M (Rust.UInt128 × Rust.UInt128 × Rust.UInt128 × Rust.UInt128 × Rust.UInt128 × Rust.UInt128 × Rust.UInt128) := do
  unless ¬((128 : UInt32) = (0 : UInt32)) do throw "attempt to calculate the remainder with a divisor of zero"
  let t17 := s % 128
  let t20 := decide (t17 < 128)
  unless t20 do throw "attempt to shift left with overflow"
  unless ¬((128 : UInt32) = (0 : UInt32)) do throw "attempt to calculate the remainder with a divisor of zero"
  let t23 := s % 128
  let t26 := decide (t23 < 128)
  unless t26 do throw "attempt to shift right with overflow"
  let t31 := decide ((Rust.cast UInt32 (1 : Int32)) < 128)
  unless t31 do throw "attempt to shift left with overflow"
  let t34 := decide ((3 : UInt8) < (128 : UInt8))
  unless t34 do throw "attempt to shift right with overflow"
  return (a &&& b, a ||| b, a ^^^ b, ~~~a, a <<< (Rust.cast Rust.UInt128 t17), a >>> (Rust.cast Rust.UInt128 t23), (a <<< (Rust.cast Rust.UInt128 (1 : Int32))) ||| (b >>> (Rust.cast Rust.UInt128 (3 : UInt8))))

def cases.wide_order (a : Rust.UInt128) (b : Rust.UInt128) : ((Option Rust.UInt128) × (Option Rust.UInt128) × Rust.UInt128 × Rust.UInt128 × Rust.UInt128 × Rust.UInt128 × Bool × Ordering) := Id.run do
  let t27 := b
  return (Rust.checkedAdd a b, Rust.checkedSub a b, Rust.saturatingAdd a b, Rust.saturatingSub a b, min a b, max a b, decide (a < b), compare a t27)

def cases.wide_arith (a : Rust.UInt128) (b : Rust.UInt128) (op : UInt8) : Rust.M Rust.UInt128 := do
  unless ¬((5 : UInt8) = (0 : UInt8)) do throw "attempt to calculate the remainder with a divisor of zero"
  if (op % 5) = 0 then
    return (← a +? b)
  else if (op % 5) = 1 then
    return (← a -? b)
  else if (op % 5) = 2 then
    return (← a *? b)
  else if (op % 5) = 3 then
    unless ¬(b = 0) do throw "attempt to divide by zero"
    return a / b
  else
    unless ¬(b = 0) do throw "attempt to calculate the remainder with a divisor of zero"
    return a % b

def cases.signed_arith (x : Rust.Int128) (y : Rust.Int128) (op : UInt8) : Rust.M Rust.Int128 := do
  unless ¬((6 : UInt8) = (0 : UInt8)) do throw "attempt to calculate the remainder with a divisor of zero"
  if (op % 6) = 0 then
    return (← x +? y)
  else if (op % 6) = 1 then
    return (← x -? y)
  else if (op % 6) = 2 then
    return (← x *? y)
  else if (op % 6) = 3 then
    unless ¬(y = 0) do throw "attempt to divide by zero"
    let t21 := (decide (y = (-1))) && (decide (x = (-170141183460469231731687303715884105728)))
    unless !t21 do throw "attempt to divide with overflow"
    return x / y
  else if (op % 6) = 4 then
    unless ¬(y = 0) do throw "attempt to calculate the remainder with a divisor of zero"
    let t27 := (decide (y = (-1))) && (decide (x = (-170141183460469231731687303715884105728)))
    unless !t27 do throw "attempt to calculate the remainder with overflow"
    return x % y
  else
    unless ¬(x = (-170141183460469231731687303715884105728)) do throw "attempt to negate with overflow"
    return -x

def cases.signed_bits (x : Rust.Int128) (y : Rust.Int128) (s : UInt32) : Rust.M (Rust.Int128 × Rust.Int128 × Rust.Int128 × Rust.Int128 × Bool × Ordering × Rust.Int128 × Rust.Int128) := do
  unless ¬((128 : UInt32) = (0 : UInt32)) do throw "attempt to calculate the remainder with a divisor of zero"
  let t6 := s % 128
  let t9 := decide (t6 < 128)
  unless t9 do throw "attempt to shift right with overflow"
  unless ¬((128 : UInt32) = (0 : UInt32)) do throw "attempt to calculate the remainder with a divisor of zero"
  let t12 := s % 128
  let t15 := decide (t12 < 128)
  unless t15 do throw "attempt to shift left with overflow"
  let t28 := y
  return (x >>> (Rust.cast Rust.Int128 t6), x <<< (Rust.cast Rust.Int128 t12), Rust.saturatingAdd x y, Rust.saturatingSub x y, decide (x ≤ y), compare x t28, min x y, ~~~x)

def cases.wide_casts (a : Rust.UInt128) (x : Rust.Int128) : (UInt64 × Int64 × Rust.Int128 × Rust.UInt128 × (Option UInt64) × (Option Int64) × (Option Rust.UInt128) × (Option Rust.Int128) × Rust.UInt128 × Rust.Int128) :=
  (Rust.cast UInt64 a, Rust.cast Int64 x, Rust.cast Rust.Int128 a, Rust.cast Rust.UInt128 x, (Rust.tryFrom UInt64 a).toOption, (Rust.tryFrom Int64 x).toOption, (Rust.tryFrom Rust.UInt128 x).toOption, (Rust.tryFrom Rust.Int128 a).toOption, Rust.cast Rust.UInt128 (Rust.cast UInt64 a), Rust.cast Rust.Int128 (Rust.cast Int64 x))

def cases.Ledger.edit (self : cases.Ledger) (r : cases.Rank) (v : UInt16) (k : UInt8) : (((Option UInt16) × (Option (cases.Rank × UInt16)) × (Option UInt16) × Bool × Bool × (Option UInt8)) × cases.Ledger) := Id.run do
  let mut self := self
  let r1 := Rust.BTreeMap.insert self.m r v
  self := { self with m := r1.1 }
  let old := r1.2
  let r2 := Rust.BTreeMap.popFirst self.m
  self := { self with m := r2.1 }
  let first := r2.2
  let t14 := r
  let r3 := Rust.BTreeMap.remove self.m t14
  self := { self with m := r3.1 }
  let gone := r3.2
  let r4 := Rust.BTreeSet.insert self.s k
  self := { self with s := r4.1 }
  let new := r4.2
  let t21 := k ^^^ 1
  let r5 := Rust.BTreeSet.remove self.s t21
  self := { self with s := r5.1 }
  let had := r5.2
  let r6 := Rust.BTreeSet.popFirst self.s
  self := { self with s := r6.1 }
  let low := r6.2
  return ((old, first, gone, new, had, low), self)

def cases.Ledger.queue (self : cases.Ledger) (x : UInt8) : (((Option UInt8) × Bool × UInt64) × cases.Ledger) := Id.run do
  let mut self := self
  self := { self with q := self.q.pushBack x }
  let r := Rust.VecDeque.popFront self.q
  self := { self with q := r.1 }
  let front := r.2
  return ((front, self.q.items.isEmpty, self.q.items.length.toUInt64), self)

def cases.by_ref (m : (Rust.BTreeMap UInt8 UInt8)) (k : UInt8) : Rust.M UInt8 := do
  let t6 := k
  let t3 := (← Rust.BTreeMap.index m t6)
  return t3

def cases.keys_of {K : Type} [Inhabited K] {V : Type} [Inhabited V] (keys : (List K)) : (Array K) :=
  keys.toArray

def cases.key_list {K : Type} [Inhabited K] [DecidableEq K] [Ord K] {V : Type} [Inhabited V] (m : (Rust.BTreeMap K V)) : (Array K) :=
  cases.keys_of (V := V) (m.entries.map (·.1))

def cases.peeks.closure0 (arg1 : Unit) (arg2 : (cases.Rank × UInt16)) : (cases.Rank × UInt16) := Id.run do
  let k := arg2.1
  let v := arg2.2
  return (k, v)

def cases.peeks.closure1 (arg1 : Unit) (arg2 : (cases.Rank × UInt16)) : (cases.Rank × UInt16) := Id.run do
  let k := arg2.1
  let v := arg2.2
  return (k, v)

def cases.peeks (l : cases.Ledger) (r : cases.Rank) : Rust.M ((Option (cases.Rank × UInt16)) × (Array cases.Rank) × (Array UInt16) × (Array (cases.Rank × UInt16)) × (Option UInt8) × (Array UInt8) × (Array UInt8) × UInt16) := do
  let t7 := r
  let t37 := r
  let t34 := (← Rust.BTreeMap.index l.m t37)
  return ((l.m.getKeyValue t7).map (cases.peeks.closure0 ()), (l.m.entries.map (·.1)).toArray, (l.m.entries.map (·.2)).toArray, ((l.m.entries).map (cases.peeks.closure1 ())).toArray, l.s.items.head?, (l.s.items).toArray, (l.q.items).toArray, t34)

def cases.lenses.Seeded.Default.default' : cases.lenses.Seeded :=
  ({ x0 := (7 : UInt16) } : cases.lenses.Seeded)

def cases.lenses.Book.bump (self : cases.lenses.Book) (k : UInt8) («by» : UInt16) : Rust.M ((Option UInt16) × cases.lenses.Book) := do
  let mut self := self
  let t9 := k
  let t5 := Rust.branch (self.tallies.get t9)
  match t5 with
  | .Continue t5_0 =>
    self := { self with tallies := self.tallies.setAt t9 { self.tallies.valueAt t9 with hits := (← (self.tallies.valueAt t9).hits +? «by») } }
    self := { self with tallies := self.tallies.setAt t9 { self.tallies.valueAt t9 with last := k } }
    return ((some (self.tallies.valueAt t9).hits : (Option UInt16)), self)
  | .Break t5_01 =>
    return ((none : (Option UInt16)), self)

def cases.lenses.Book.touch (self : cases.lenses.Book) (k : UInt8) (j : UInt8) : Rust.M ((Except UInt8 UInt8) × cases.lenses.Book) := do
  let mut self := self
  let t8 := k
  let t5 := self.tallies.get t8
  match t5 with
  | some t5_0 =>
    self := { self with tallies := self.tallies.setAt t8 { self.tallies.valueAt t8 with last := j } }
  | none =>
    pure ()
  let t17 := j
  let t14 := self.tallies.get t17
  match t14 with
  | some t14_0 =>
    self := { self with tallies := self.tallies.setAt t17 { self.tallies.valueAt t17 with hits := Rust.saturatingAdd (self.tallies.valueAt t17).hits 1 } }
    let t27 := k
    let t22 := Rust.branchExcept (Rust.okOr (self.tallies.get t27) (1 : UInt8))
    match t22 with
    | .Continue t22_0 =>
      self := { self with tallies := self.tallies.setAt t27 { self.tallies.valueAt t27 with hits := (self.tallies.valueAt t27).hits ^^^ 1 } }
      let t38 := k ^^^ j
      let t43 := "a tally"
      unless (self.tallies.get t38).isSome do throw t43
      return ((Except.ok (self.tallies.valueAt t38).last : (Except UInt8 UInt8)), self)
    | .Break residual =>
      return ((Rust.fromResidualExcept residual : (Except UInt8 UInt8)), self)
  | none =>
    return ((Except.error (0 : UInt8) : (Except UInt8 UInt8)), self)

def cases.lenses.Book.moved_key (self : cases.lenses.Book) (k : UInt8) : ((Option UInt8) × cases.lenses.Book) := Id.run do
  let mut self := self
  let mut k := k
  let t8 := k
  let key := t8
  let t4 := Rust.branch (self.tallies.get key)
  match t4 with
  | .Continue t4_0 =>
    k := k ^^^ 1
    self := { self with tallies := self.tallies.setAt key { self.tallies.valueAt key with last := k } }
    return ((some k : (Option UInt8)), self)
  | .Break t4_01 =>
    return ((none : (Option UInt8)), self)

def cases.lenses.Book.count.closure0 (arg1 : UInt8) : cases.lenses.Tally := Id.run do
  let t3 := arg1
  return ({ hits := (100 : UInt16), last := t3 } : cases.lenses.Tally)

def cases.lenses.Book.count (self : cases.lenses.Book) (k : UInt8) (j : UInt8) : Rust.M ((UInt16 × UInt16) × cases.lenses.Book) := do
  let mut self := self
  self := { self with nested := self.nested.orInsertWith k (fun _ => (Rust.BTreeMap.empty : (Rust.BTreeMap UInt8 UInt16))) }
  self := { self with nested := self.nested.setAt k ((self.nested.valueAt k).orInsertWith j (fun _ => (0 : UInt16))) }
  self := { self with nested := self.nested.setAt k ((self.nested.valueAt k).setAt j (← ((self.nested.valueAt k).valueAt j) +? 1)) }
  self := { self with tallies := self.tallies.orInsertWith k (fun _ => ({ hits := (0 : UInt16), last := (0 : UInt8) } : cases.lenses.Tally)) }
  self := { self with tallies := self.tallies.setAt k { self.tallies.valueAt k with hits := Rust.saturatingAdd (self.tallies.valueAt k).hits 1 } }
  self := { self with seeds := self.seeds.orInsertWith j (fun _ => (cases.lenses.Seeded.Default.default')) }
  self := { self with seeds := self.seeds.setAt j { self.seeds.valueAt j with x0 := (← (self.seeds.valueAt j).x0 +? 1) } }
  self := { self with tallies := self.tallies.orInsertWith j (fun _ => (cases.lenses.Book.count.closure0 j)) }
  self := { self with tallies := self.tallies.setAt j { self.tallies.valueAt j with last := (self.tallies.valueAt j).last ^^^ k } }
  let t32 := self.seeds.get (k ^^^ 1)
  match t32 with
  | none =>
    self := { self with seeds := self.seeds.setAt (k ^^^ 1) ({ x0 := k.toUInt16 } : cases.lenses.Seeded) }
  | some _ =>
    pure ()
  let t49 := k
  let t46 := (← Rust.BTreeMap.index self.nested t49)
  let t51 := j
  let t44 := (← Rust.BTreeMap.index t46 t51)
  let t56 := j
  let t53 := (← Rust.BTreeMap.index self.seeds t56)
  return ((t44, t53.x0), self)

def cases.lenses.vacant (e : (Option cases.lenses.Seeded)) : Bool := Id.run do
  match e with
  | none =>
    return true
  | some _ =>
    return false

def cases.lenses.Book.seed_vacant (self : cases.lenses.Book) (k : UInt8) : (Bool × cases.lenses.Book) := Id.run do
  let t4 := self.seeds.get k
  return (cases.lenses.vacant t4, self)

def cases.lenses.Book.seed_loop0 {arg : UInt64} {r : UInt64} (self : cases.lenses.Book) (s : UInt16) (i : UInt64) : Rust.M UInt16 := do
  let mut s := s
  let mut i := i
  if i < arg then
    let t18 := i
    let t19 := decide (t18 < 16)
    unless t19 do throw "attempt to shift left with overflow"
    s := s ^^^ (1 <<< t18.toUInt16)
    i := (← i +? 1)
    return (← cases.lenses.Book.seed_loop0 (arg := arg) (r := r) self s i)
  else
    return s
partial_fixpoint

def cases.lenses.Book.seed_loop1 {arg : UInt64} {r : UInt64} (self : cases.lenses.Book) (s : UInt16) («by» : UInt64) : Rust.M (UInt16 × cases.lenses.Book) := do
  let mut s := s
  let mut «by» := «by»
  if «by» > 0 then
    let t29 := «by»
    let t30 := decide (t29 < 16)
    unless t30 do throw "attempt to shift left with overflow"
    s := s ^^^ (256 <<< t29.toUInt16)
    «by» := (← «by» -? 1)
    return (← cases.lenses.Book.seed_loop1 (arg := arg) (r := r) self s «by»)
  else
    let by1 := s
    return ((by1, self))
partial_fixpoint

def cases.lenses.Book.seed {arg : UInt64} {r : UInt64} (self : cases.lenses.Book) (k : UInt8) (f : (Option UInt16)) : Rust.M (UInt16 × cases.lenses.Book) := do
  let mut self := self
  let arg1 := ({ x0 := (← Rust.expect f "called `Option::unwrap()` on a `None` value") } : cases.lenses.Seeded)
  self := { self with seeds := self.seeds.orInsertWith k (fun _ => arg1) }
  let mut s := (self.seeds.valueAt k).x0
  let i : UInt64 := 0
  let r1 ← cases.lenses.Book.seed_loop0 (arg := arg) (r := r) self s i
  s := r1
  let «by» := r
  let r2 ← cases.lenses.Book.seed_loop1 (arg := arg) (r := r) self s «by»
  return r2

def cases.lenses.Book.eager (self : cases.lenses.Book) (k : UInt8) (f : (Option UInt16)) (named : Bool) : Rust.M ((UInt16 × UInt8) × cases.lenses.Book) := do
  let mut self := self
  let r ← cases.lenses.Book.seed (arg := 3) (r := 2) self k f
  let s := r.1
  self := r.2
  let mut name : (Option String) := default
  if named then
    name := (some "a tally" : (Option String))
  else
    name := (none : (Option String))
  let t17 := k
  let t19 := (← Rust.expect name "called `Option::unwrap()` on a `None` value")
  unless (self.tallies.get t17).isSome do throw t19
  return ((s, (self.tallies.valueAt t17).last), self)

def cases.lenses.Book.logs (self : cases.lenses.Book) (x : UInt8) : (((Array UInt8) × (Option (Array UInt8)) × cases.lenses.Tally) × cases.lenses.Book) := Id.run do
  let mut self := self
  self := { self with log := some (self.log.getD (#[] : (Array UInt8))) }
  self := { self with log := some (self.log.get!.push x) }
  self := { self with log := some (self.log.getD (#[] : (Array UInt8))) }
  let taken := self.log.get!
  self := { self with log := some (#[] : (Array UInt8)) }
  self := { self with log := some (self.log.getD (#[] : (Array UInt8))) }
  self := { self with log := some (self.log.get!.push (x ^^^ 1)) }
  let old := self.log
  self := { self with log := (none : (Option (Array UInt8))) }
  return ((taken, old, ({ hits := (0 : UInt16), last := (0 : UInt8) } : cases.lenses.Tally)), self)

def cases.lenses.Book.«end».closure0 (arg1 : UInt8) (n : (Rust.BTreeMap UInt8 UInt16)) : ((Option UInt16) × UInt8) := Id.run do
  let t6 := arg1
  let t5 := t6
  return (n.get t5, t5)

def cases.lenses.Book.«end».closure1 (arg1 : Unit) (n : UInt16) : Bool :=
  decide (n ≠ 0)

def cases.lenses.Book.«end» (self : cases.lenses.Book) (k : UInt8) (j : UInt8) : Rust.M (Bool × cases.lenses.Book) := do
  let mut self := self
  let t8 := k
  let r := ((self.nested.get t8).map (cases.lenses.Book.«end».closure0 j)).getD default
  let n := r.1
  let t13 := n.filter (cases.lenses.Book.«end».closure1 ())
  match t13 with
  | some t13_0 =>
    self := { self with nested := self.nested.setAt t8 ((self.nested.valueAt t8).setAt r.2 (← ((self.nested.valueAt t8).valueAt r.2) -? 1)) }
    return (true, self)
  | none =>
    return (false, self)

def cases.lenses.Book.raise.closure0 (arg1 : UInt8) (n : (Rust.BTreeMap UInt8 UInt16)) : Rust.M ((Option UInt16) × UInt8) := do
  let t9 := arg1
  let t7 := t9
  let t5 := (← t7 +? 1)
  let key := t5
  return (n.get key, key)

def cases.lenses.Book.raise_loop (self : cases.lenses.Book) (t12 : UInt8) (iter : (List UInt16)) (r : ((Option UInt16) × UInt8)) : Rust.M ((Except UInt8 UInt16) × cases.lenses.Book) := do
  let mut self := self
  let mut iter := iter
  let r1 := Rust.listNext iter
  iter := r1.1
  let t26 := r1.2
  match id t26 with
  | none =>
    return (((Except.ok ((self.nested.valueAt t12).valueAt r.2) : (Except UInt8 UInt16)), self))
  | some t26_0 =>
    let t35 := t26_0
    let b := t35
    self := { self with nested := self.nested.setAt t12 ((self.nested.valueAt t12).setAt r.2 (← ((self.nested.valueAt t12).valueAt r.2) +? b)) }
    return (← cases.lenses.Book.raise_loop self t12 iter r)
partial_fixpoint

def cases.lenses.Book.raise (self : cases.lenses.Book) (k : UInt8) (j : UInt8) («by» : (Array UInt16)) : Rust.M ((Except UInt8 UInt16) × cases.lenses.Book) := do
  let t12 := k
  let r ← Rust.lensM (self.nested.get t12) (cases.lenses.Book.raise.closure0 j)
  let t6 := Rust.branchExcept (Rust.okOr r.1 (0 : UInt8))
  match t6 with
  | .Continue t6_0 =>
    let iter := «by».toList
    let r2 ← cases.lenses.Book.raise_loop self t12 iter r
    return r2
  | .Break residual =>
    return ((Rust.fromResidualExcept residual : (Except UInt8 UInt16)), self)

def cases.lenses.Book.unsend.closure0 (arg1 : UInt8) (p : cases.lenses.Peer) : ((Option (Option UInt16)) × UInt8) := Id.run do
  let t6 := arg1
  let t5 := t6
  return (p.sent.get t5, t5)

def cases.lenses.Book.unsend.closure1 (arg1 : UInt8) (p : cases.lenses.Peer) : ((Option (Option UInt16)) × UInt8) := Id.run do
  let t6 := arg1
  let t5 := t6
  return (p.sent.get t5, t5)

def cases.lenses.Book.unsend.closure2 (arg1 : Unit) (s : (Option UInt16)) : ((Option UInt16) × (Option UInt16)) := Id.run do
  let mut s := s
  let ret := s
  s := (none : (Option UInt16))
  return (ret, s)

def cases.lenses.Book.unsend.closure3 (arg1 : UInt8) (p : cases.lenses.Peer) : ((Option (Option UInt16)) × cases.lenses.Peer) := Id.run do
  let mut p := p
  let t6 := arg1
  let t5 := t6
  let r := Rust.BTreeMap.remove p.sent t5
  p := { p with sent := r.1 }
  return (r.2, p)

def cases.lenses.Book.unsend.closure4 (arg1 : Unit) (p : cases.lenses.Peer) : cases.lenses.Peer := Id.run do
  let mut p := p
  p := { p with answering := !p.answering }
  return p

def cases.lenses.Book.unsend.closure5 (arg1 : Unit) (t : cases.lenses.Tally) : Rust.M (UInt8 × cases.lenses.Tally) := do
  let mut t := t
  t := { t with hits := (← t.hits +? 1) }
  return (t.last, t)

def cases.lenses.Book.unsend (self : cases.lenses.Book) (k : UInt8) (j : UInt8) : Rust.M (((Option UInt16) × (Option UInt16) × (Option Unit) × (Option UInt8)) × cases.lenses.Book) := do
  let mut self := self
  let t9 := k
  let r := ((self.peers.get t9).map (cases.lenses.Book.unsend.closure0 j)).getD default
  let r1 := r.1.map (fun x => (x, (none : (Option UInt16))))
  self := if r1.isSome then { self with peers := self.peers.setAt t9 { self.peers.valueAt t9 with sent := (self.peers.valueAt t9).sent.setAt r.2 r1.get!.2 } } else self
  let mut taken := r1.bind Prod.fst
  if taken.isNone then
    let t20 := j
    let r2 := ((self.peers.get t20).map (cases.lenses.Book.unsend.closure1 j)).getD default
    let r3 := r2.1.map (cases.lenses.Book.unsend.closure2 ())
    self := if r3.isSome then { self with peers := self.peers.setAt t20 { self.peers.valueAt t20 with sent := (self.peers.valueAt t20).sent.setAt r2.2 r3.get!.2 } } else self
    taken := r3.bind Prod.fst
  let t28 := j
  let r4 := (self.peers.get t28).map (cases.lenses.Book.unsend.closure3 k)
  self := if r4.isSome then { self with peers := self.peers.setAt t28 r4.get!.2 } else self
  let removed := r4.bind Prod.fst
  let t35 := k
  let r5 := (self.peers.get t35).map (cases.lenses.Book.unsend.closure4 ())
  self := if r5.isSome then { self with peers := self.peers.setAt t35 r5.get! } else self
  let flipped := r5.map (fun _ => ())
  let t41 := k
  let r6 ← Rust.mapM (self.tallies.get t41) (cases.lenses.Book.unsend.closure5 ())
  self := if r6.isSome then { self with tallies := self.tallies.setAt t41 r6.get!.2 } else self
  let hit := r6.map Prod.fst
  return ((taken, removed.join, flipped, hit), self)

def cases.lenses.Book.retell.closure0 (arg1 : Unit) (s : (Option UInt16)) : (Option UInt16) :=
  s

def cases.lenses.Book.retell.closure1 (arg1 : Bool) (arg2 : (Option UInt16)) : Bool := Id.run do
  let t3 := arg1
  return t3

def cases.lenses.Book.retell.closure2 (arg1 : Unit) (t : cases.lenses.Tally) : Bool :=
  decide (t.hits > 1)

def cases.lenses.Book.retell (self : cases.lenses.Book) (k : UInt8) (j : UInt8) (x : UInt16) : Rust.M ((Except UInt8 Bool) × cases.lenses.Book) := do
  let mut self := self
  let t9 := k
  let t11 := "a peer"
  unless (self.peers.get t9).isSome do throw t11
  let t16 := j
  if (self.peers.valueAt t9).sent.containsKey t16 then
    let t21 := j
    let s := ((self.peers.valueAt t9).sent.get t21).bind (cases.lenses.Book.retell.closure0 ())
    let t27 := "sent"
    unless s.isSome do throw t27
    self := { self with peers := self.peers.setAt t9 { self.peers.valueAt t9 with sent := (self.peers.valueAt t9).sent.setAt t21 (some x) } }
  let t34 := j
  let t29 := Rust.branchExcept (Rust.okOr (self.peers.get t34) (0 : UInt8))
  match t29 with
  | .Continue t29_0 =>
    let t47 := k
    let t41 := Rust.branchExcept (Rust.okOr (((self.peers.valueAt t34).sent.get t47).filter (cases.lenses.Book.retell.closure1 (self.peers.valueAt t34).answering)) (1 : UInt8))
    match t41 with
    | .Continue t41_0 =>
      self := { self with peers := self.peers.setAt t34 { self.peers.valueAt t34 with sent := (self.peers.valueAt t34).sent.setAt t47 (none : (Option UInt16)) } }
      let t62 := k
      return ((Except.ok (Option.any (cases.lenses.Book.retell.closure2 ()) (self.tallies.get t62)) : (Except UInt8 Bool)), self)
    | .Break residual1 =>
      return ((Rust.fromResidualExcept residual1 : (Except UInt8 Bool)), self)
  | .Break residual =>
    return ((Rust.fromResidualExcept residual : (Except UInt8 Bool)), self)

def cases.lenses.Book.drain.closure0 (arg1 : Unit) (p : cases.lenses.Primed) : UInt8 :=
  p.x0

def cases.lenses.Book.drain.closure1 (arg1 : UInt8) (arg2 : UInt8) (p : cases.lenses.Peer) : Rust.M (Bool × cases.lenses.Peer) := do
  let mut p := p
  let j := arg2
  p := { p with answering := !p.answering }
  let t7 := (← j *? 90)
  let t10 := (p.sent.len).toUInt8
  let t15 := arg1
  return (decide ((← t7 +? t10) > t15), p)

def cases.lenses.Book.drain.closure2 (arg1 : Unit) (p : cases.lenses.Primed) : UInt8 :=
  p.x0

def cases.lenses.Primed.Default.default' : cases.lenses.Primed :=
  ({ x0 := (9 : UInt8) } : cases.lenses.Primed)

def cases.lenses.Book.drain (self : cases.lenses.Book) (k : UInt8) : Rust.M ((((Array UInt8) × (Option cases.lenses.Seeded)) × ((Option UInt8) × (Option UInt8))) × cases.lenses.Book) := do
  let mut self := self
  let r := self.log.map (fun x => (x, (#[] : (Array UInt8))))
  self := if r.isSome then { self with log := some r.get!.2 } else self
  let log := (r.map Prod.fst).getD (#[] : (Array UInt8))
  let t11 := k
  let r1 := (self.seeds.get t11).map (fun x => (x, (cases.lenses.Seeded.Default.default')))
  self := if r1.isSome then { self with seeds := self.seeds.setAt t11 r1.get!.2 } else self
  let seed := r1.map Prod.fst
  let mut primed := (some ({ x0 := k } : cases.lenses.Primed) : (Option cases.lenses.Primed))
  let r2 := primed.map (fun x => (x, (cases.lenses.Primed.Default.default')))
  primed := if r2.isSome then some r2.get!.2 else primed
  let was := (r2.map Prod.fst).map (cases.lenses.Book.drain.closure0 ())
  self := { self with peers := (← Rust.BTreeMap.retainM self.peers (cases.lenses.Book.drain.closure1 k)) }
  return (((log, seed), (was, primed.map (cases.lenses.Book.drain.closure2 ()))), self)

def cases.text.measure (s : String) : (UInt64 × Bool × (Array UInt8)) := Id.run do
  let t7 := Rust.asBytes s
  return (Rust.strLen s, s.isEmpty, t7)

def cases.text.cut (s : String) (b : UInt64) (e : UInt64) (how : UInt8) : Rust.M String := do
  unless ¬((4 : UInt8) = (0 : UInt8)) do throw "attempt to calculate the remainder with a divisor of zero"
  let mut t5 : String := default
  if (how % 4) = 0 then
    let t10 := (← Rust.strSliceTo s e)
    let t9 := t10
    t5 := t9
  else if (how % 4) = 1 then
    let t15 := (← Rust.strSliceFrom s b)
    let t14 := t15
    t5 := t14
  else if (how % 4) = 2 then
    let t20 := (← Rust.strSlice s (b, e).1 (b, e).2)
    let t19 := t20
    t5 := t19
  else
    let t26 := s
    let t25 := t26
    t5 := t25
  return t5

def cases.text.search (s : String) (c : Char) (p : String) (i : UInt64) : ((Option UInt64) × Bool × Bool × (Option UInt8)) := Id.run do
  let t17 := Rust.asBytes s
  return (Rust.strFind s c, p.isPrefixOf s, s.toList.head? == some c, t17[i.toNat]?)

def cases.text.tails.closure0 (arg1 : UInt8) (arg2 : UInt8) : Bool := Id.run do
  let t6 := arg2
  let b := t6
  let t7 := arg1
  return decide (b = t7)

def cases.text.tails.closure1 (arg1 : Unit) (b : UInt8) : Rust.M UInt8 := do
  return (← b +? 1)

def cases.text.tails (v : (Array UInt8)) (x : UInt8) : Rust.M (UInt64 × UInt64) := do
  return ((((v.toList).reverse).takeWhile (cases.text.tails.closure0 x)).length.toUInt64, (← Rust.run (Rust.lazyMap (cases.text.tails.closure1 ()) (Rust.lazy (v.toList)))).length.toUInt64)

def cases.text.last_bumped.closure0 (arg1 : Unit) (b : UInt8) : Rust.M UInt8 := do
  return (← b +? 1)

def cases.text.last_bumped (v : (Array UInt8)) : Rust.M (Option UInt8) := do
  let mut it := Rust.lazyRev (Rust.lazyMap (cases.text.last_bumped.closure0 ()) (Rust.lazy (v.toList)))
  let r ← Rust.listNextM it
  it := r.1
  return r.2

def cases.text.find_bumped.closure0 (arg1 : Unit) (b : UInt8) : Rust.M UInt8 := do
  return (← b +? 1)

def cases.text.find_bumped_loop (x : UInt8) (n : UInt8) (iter : (List (Rust.Lazy UInt8))) : Rust.M (Option UInt8) := do
  let mut n := n
  let mut iter := iter
  let r ← Rust.listNextM iter
  iter := r.1
  let t13 := r.2
  match id t13 with
  | none =>
    return (none : (Option UInt8))
  | some b =>
    if b = x then
      return (some n : (Option UInt8))
    else
      n := (← n +? 1)
      return (← cases.text.find_bumped_loop x n iter)
partial_fixpoint

def cases.text.find_bumped (v : (Array UInt8)) (x : UInt8) : Rust.M (Option UInt8) := do
  let n : UInt8 := 0
  let iter := Rust.lazyMap (cases.text.find_bumped.closure0 ()) (Rust.lazy (v.toList))
  let r1 ← cases.text.find_bumped_loop x n iter
  return r1

def cases.text.loops_loop0 (v : (Array UInt8)) (m : (Rust.BTreeMap UInt8 UInt16)) (s : (Rust.BTreeSet UInt8)) (o : (Option UInt8)) (q : (Rust.VecDeque UInt8)) (range : UInt16) (iter : (UInt8 × UInt8)) : Rust.M UInt16 := do
  let mut range := range
  let mut iter := iter
  let r := Rust.rangeNext iter
  iter := r.1
  let t15 := r.2
  match id t15 with
  | none =>
    return range
  | some i =>
    let t21 := i.toUInt16
    range := (← range +? t21)
    return (← cases.text.loops_loop0 v m s o q range iter)
partial_fixpoint

def cases.text.loops_loop1 (v : (Array UInt8)) (m : (Rust.BTreeMap UInt8 UInt16)) (s : (Rust.BTreeSet UInt8)) (o : (Option UInt8)) (q : (Rust.VecDeque UInt8)) (range : UInt16) (items : UInt16) (iter1 : (List UInt8)) : Rust.M UInt16 := do
  let mut items := items
  let mut iter1 := iter1
  let r1 := Rust.listNext iter1
  iter1 := r1.1
  let t33 := r1.2
  match id t33 with
  | none =>
    return items
  | some x =>
    let t41 := items
    let t40 := (← t41 *? 3)
    let t43 := x.toUInt16
    let t39 := (← t40 +? t43)
    unless ¬((1000 : UInt16) = (0 : UInt16)) do throw "attempt to calculate the remainder with a divisor of zero"
    items := t39 % 1000
    return (← cases.text.loops_loop1 v m s o q range items iter1)
partial_fixpoint

def cases.text.loops_loop2 (v : (Array UInt8)) (m : (Rust.BTreeMap UInt8 UInt16)) (s : (Rust.BTreeSet UInt8)) (o : (Option UInt8)) (q : (Rust.VecDeque UInt8)) (range : UInt16) (items : UInt16) (iter2 : (List UInt8)) : Rust.M UInt16 := do
  let mut items := items
  let mut iter2 := iter2
  let r2 := Rust.listNext iter2
  iter2 := r2.1
  let t52 := r2.2
  match id t52 with
  | none =>
    return items
  | some x1 =>
    items := items ^^^ (x1.toUInt16)
    return (← cases.text.loops_loop2 v m s o q range items iter2)
partial_fixpoint

def cases.text.loops_loop3 (m : (Rust.BTreeMap UInt8 UInt16)) (s : (Rust.BTreeSet UInt8)) (o : (Option UInt8)) (q : (Rust.VecDeque UInt8)) (range : UInt16) (items : UInt16) (iter3 : (List UInt8)) : Rust.M UInt16 := do
  let mut items := items
  let mut iter3 := iter3
  let r3 := Rust.listNext iter3
  iter3 := r3.1
  let t65 := r3.2
  match id t65 with
  | none =>
    return items
  | some x2 =>
    let t72 := items
    let t73 := x2.toUInt16
    let t71 := (← t72 +? t73)
    unless ¬((1000 : UInt16) = (0 : UInt16)) do throw "attempt to calculate the remainder with a divisor of zero"
    items := t71 % 1000
    return (← cases.text.loops_loop3 m s o q range items iter3)
partial_fixpoint

def cases.text.loops_loop4 (m : (Rust.BTreeMap UInt8 UInt16)) (s : (Rust.BTreeSet UInt8)) (o : (Option UInt8)) (q : (Rust.VecDeque UInt8)) (range : UInt16) (items : UInt16) (map : UInt16) (iter4 : (List (UInt8 × UInt16))) : Rust.M UInt16 := do
  let mut map := map
  let mut iter4 := iter4
  let r4 := Rust.listNext iter4
  iter4 := r4.1
  let t83 := r4.2
  match id t83 with
  | none =>
    return map
  | some t83_0 =>
    let k := t83_0.1
    let x3 := t83_0.2
    let t93 := map
    let t90 := ((← t93 *? 7) ^^^ (k.toUInt16)) ^^^ x3
    unless ¬((1000 : UInt16) = (0 : UInt16)) do throw "attempt to calculate the remainder with a divisor of zero"
    map := t90 % 1000
    return (← cases.text.loops_loop4 m s o q range items map iter4)
partial_fixpoint

def cases.text.loops_loop5 (m : (Rust.BTreeMap UInt8 UInt16)) (s : (Rust.BTreeSet UInt8)) (o : (Option UInt8)) (q : (Rust.VecDeque UInt8)) (range : UInt16) (items : UInt16) (map : UInt16) (iter5 : (List UInt8)) : Rust.M UInt16 := do
  let mut map := map
  let mut iter5 := iter5
  let r5 := Rust.listNext iter5
  iter5 := r5.1
  let t105 := r5.2
  match id t105 with
  | none =>
    return map
  | some k1 =>
    let t111 := k1.toUInt16
    map := (← map +? t111)
    return (← cases.text.loops_loop5 m s o q range items map iter5)
partial_fixpoint

def cases.text.loops_loop6 (m : (Rust.BTreeMap UInt8 UInt16)) (s : (Rust.BTreeSet UInt8)) (o : (Option UInt8)) (q : (Rust.VecDeque UInt8)) (range : UInt16) (items : UInt16) (map : UInt16) (iter6 : (List (UInt8 × UInt16))) : Rust.M UInt16 := do
  let mut map := map
  let mut iter6 := iter6
  let r6 := Rust.listNext iter6
  iter6 := r6.1
  let t120 := r6.2
  match id t120 with
  | none =>
    return map
  | some t120_0 =>
    let k2 := t120_0.1
    let x4 := t120_0.2
    let t128 := map ^^^ x4
    unless ¬((1000 : UInt16) = (0 : UInt16)) do throw "attempt to calculate the remainder with a divisor of zero"
    let t127 := t128 % 1000
    let t132 := k2.toUInt16
    map := (← t127 +? t132)
    return (← cases.text.loops_loop6 m s o q range items map iter6)
partial_fixpoint

def cases.text.loops_loop7 (s : (Rust.BTreeSet UInt8)) (o : (Option UInt8)) (q : (Rust.VecDeque UInt8)) (range : UInt16) (items : UInt16) (map : UInt16) (iter7 : (List UInt8)) : Rust.M UInt16 := do
  let mut map := map
  let mut iter7 := iter7
  let r7 := Rust.listNext iter7
  iter7 := r7.1
  let t142 := r7.2
  match id t142 with
  | none =>
    return map
  | some k3 =>
    map := map ^^^ (k3.toUInt16)
    return (← cases.text.loops_loop7 s o q range items map iter7)
partial_fixpoint

def cases.text.loops_loop8 (s : (Rust.BTreeSet UInt8)) (o : (Option UInt8)) (q : (Rust.VecDeque UInt8)) (range : UInt16) (items : UInt16) (map : UInt16) (set : UInt16) (iter8 : (List UInt8)) : Rust.M UInt16 := do
  let mut set := set
  let mut iter8 := iter8
  let r8 := Rust.listNext iter8
  iter8 := r8.1
  let t156 := r8.2
  match id t156 with
  | none =>
    return set
  | some k4 =>
    let t164 := set
    let t163 := (← t164 *? 5)
    let t166 := k4.toUInt16
    let t162 := (← t163 +? t166)
    unless ¬((1000 : UInt16) = (0 : UInt16)) do throw "attempt to calculate the remainder with a divisor of zero"
    set := t162 % 1000
    return (← cases.text.loops_loop8 s o q range items map set iter8)
partial_fixpoint

def cases.text.loops_loop9 (o : (Option UInt8)) (q : (Rust.VecDeque UInt8)) (range : UInt16) (items : UInt16) (map : UInt16) (set : UInt16) (iter9 : (List UInt8)) : Rust.M UInt16 := do
  let mut set := set
  let mut iter9 := iter9
  let r9 := Rust.listNext iter9
  iter9 := r9.1
  let t175 := r9.2
  match id t175 with
  | none =>
    return set
  | some k5 =>
    set := set ^^^ (k5.toUInt16)
    return (← cases.text.loops_loop9 o q range items map set iter9)
partial_fixpoint

def cases.text.loops_loop10 (o : (Option UInt8)) (q : (Rust.VecDeque UInt8)) (range : UInt16) (items : UInt16) (map : UInt16) (set : UInt16) (iter10 : (List UInt8)) : Rust.M UInt16 := do
  let mut set := set
  let mut iter10 := iter10
  let r10 := Rust.listNext iter10
  iter10 := r10.1
  let t188 := r10.2
  match id t188 with
  | none =>
    return set
  | some x5 =>
    let t194 := x5.toUInt16
    set := (← set +? t194)
    return (← cases.text.loops_loop10 o q range items map set iter10)
partial_fixpoint

def cases.text.loops_loop11 (q : (Rust.VecDeque UInt8)) (range : UInt16) (items : UInt16) (map : UInt16) (set : UInt16) (iter11 : (List UInt8)) : Rust.M UInt16 := do
  let mut set := set
  let mut iter11 := iter11
  let r11 := Rust.listNext iter11
  iter11 := r11.1
  let t202 := r11.2
  match id t202 with
  | none =>
    return set
  | some x6 =>
    set := set ^^^ (x6.toUInt16)
    return (← cases.text.loops_loop11 q range items map set iter11)
partial_fixpoint

def cases.text.loops_loop12 (q : (Rust.VecDeque UInt8)) (range : UInt16) (items : UInt16) (map : UInt16) (set : UInt16) (iter12 : (List UInt8)) : Rust.M (UInt16 × UInt16 × UInt16 × UInt16 × UInt16) := do
  let mut set := set
  let mut iter12 := iter12
  let r12 := Rust.listNext iter12
  iter12 := r12.1
  let t215 := r12.2
  match id t215 with
  | none =>
    return ((range, items, map, set, (q.items.length.toUInt64).toUInt16))
  | some x7 =>
    let t223 := set
    let t221 := (← t223 *? 3) ^^^ (x7.toUInt16)
    unless ¬((1000 : UInt16) = (0 : UInt16)) do throw "attempt to calculate the remainder with a divisor of zero"
    set := t221 % 1000
    return (← cases.text.loops_loop12 q range items map set iter12)
partial_fixpoint

def cases.text.loops (n : UInt8) (v : (Array UInt8)) (m : (Rust.BTreeMap UInt8 UInt16)) (s : (Rust.BTreeSet UInt8)) (o : (Option UInt8)) (q : (Rust.VecDeque UInt8)) : Rust.M (UInt16 × UInt16 × UInt16 × UInt16 × UInt16) := do
  let mut range : UInt16 := 0
  let iter := ((0 : UInt8), n)
  let r13 ← cases.text.loops_loop0 v m s o q range iter
  range := r13
  let mut items : UInt16 := 0
  let t29 := v
  let iter1 := t29.toList
  let r14 ← cases.text.loops_loop1 v m s o q range items iter1
  items := r14
  let iter2 := v.toList
  let r15 ← cases.text.loops_loop2 v m s o q range items iter2
  items := r15
  let iter3 := v.toList
  let r16 ← cases.text.loops_loop3 m s o q range items iter3
  items := r16
  let mut map : UInt16 := 0
  let iter4 := m.entries
  let r17 ← cases.text.loops_loop4 m s o q range items map iter4
  map := r17
  let iter5 := m.entries.map (·.1)
  let r18 ← cases.text.loops_loop5 m s o q range items map iter5
  map := r18
  let iter6 := (Rust.BTreeMap.clone m).entries
  let r19 ← cases.text.loops_loop6 m s o q range items map iter6
  map := r19
  let iter7 := (Rust.BTreeMap.clone m).entries.map (·.1)
  let r20 ← cases.text.loops_loop7 s o q range items map iter7
  map := r20
  let mut set : UInt16 := 0
  let iter8 := s.items
  let r21 ← cases.text.loops_loop8 s o q range items map set iter8
  set := r21
  let iter9 := s.items
  let r22 ← cases.text.loops_loop9 o q range items map set iter9
  set := r22
  let iter10 := o.toList
  let r23 ← cases.text.loops_loop10 o q range items map set iter10
  set := r23
  let iter11 := o.toList
  let r24 ← cases.text.loops_loop11 q range items map set iter11
  set := r24
  let iter12 := q.items
  let r25 ← cases.text.loops_loop12 q range items map set iter12
  return r25

def cases.text.classify (c : Char) : (UInt8 × UInt32 × UInt8 × Int8 × Int64 × Char) := Id.run do
  let mut «class» : UInt8 := default
  if c = 'a' then
    «class» := (1 : UInt8)
  else if c = '/' then
    «class» := (2 : UInt8)
  else if c = (Char.ofNat 92) then
    «class» := (2 : UInt8)
  else if c = (Char.ofNat 233) then
    «class» := (3 : UInt8)
  else if c = (Char.ofNat 1114111) then
    «class» := (4 : UInt8)
  else
    «class» := (0 : UInt8)
  return («class», c.val, (c.val).toUInt8, Rust.cast Int8 (c.val), Rust.cast Int64 (c.val), Char.ofNat ((c.val).toUInt8).toNat)

def cases.text.shadowed {Char'' : Type} [Inhabited Char''] {UInt8'' : Type} [Inhabited UInt8''] {Int'' : Type} [Inhabited Int''] {Sub'' : Type} [Inhabited Sub''] (s : String) (b : UInt8) (arg3 : Char'') (arg4 : UInt8'') (arg5 : Int'') (x : Int') (arg7 : Sub'') (y : Sub) : (Bool × Char × UInt8 × UInt8) :=
  (s.toList.head? == some (Char.ofNat b.toNat), Char.ofNat b.toNat, x.x0, y.turn)

def cases.text.Countdown.Iterator.next (self : cases.text.Countdown) : ((Option UInt8) × cases.text.Countdown) := Id.run do
  let mut self := self
  let t3 := Rust.branch (Rust.checkedSub self.x0 (1 : UInt8))
  match t3 with
  | .Continue val =>
    self := { self with x0 := val }
    return ((some self.x0 : (Option UInt8)), self)
  | .Break t3_01 =>
    return ((none : (Option UInt8)), self)

def cases.text.countdown_loop (t : UInt16) (iter : cases.text.Countdown) : Rust.M UInt16 := do
  let mut t := t
  let mut iter := iter
  let r := cases.text.Countdown.Iterator.next iter
  let t10 := r.1
  iter := r.2
  match id t10 with
  | none =>
    return (t)
  | some x =>
    let t17 := x.toUInt16
    let t16 := (← t17 *? 2)
    t := (← t +? t16)
    return (← cases.text.countdown_loop t iter)
partial_fixpoint

def cases.text.countdown (n : UInt8) : Rust.M UInt16 := do
  let t : UInt16 := 0
  let iter := ({ x0 := n } : cases.text.Countdown)
  let r1 ← cases.text.countdown_loop t iter
  return r1

def cases.adaptors.sift.closure0 (arg1 : UInt8) (arg2 : UInt8) : Bool := Id.run do
  let t6 := arg2
  let b := t6
  let t7 := arg1
  return decide (b > t7)

def cases.adaptors.sift.closure1 (arg1 : UInt8) (arg2 : UInt8) : (Option UInt8) := Id.run do
  let b := arg2
  let t6 := arg1
  return Rust.checkedAdd b t6

def cases.adaptors.sift.closure2 (arg1 : UInt8) (arg2 : UInt8) : (Vector UInt8 2) := Id.run do
  let b := arg2
  let t6 := arg1
  return #v[b, t6]

def cases.adaptors.sift.closure3 (arg1 : UInt8) (arg2 : UInt8) : Bool := Id.run do
  let b := arg2
  let t6 := arg1
  return decide (b = t6)

def cases.adaptors.sift.closure4 (arg1 : UInt8) (arg2 : UInt8) : (Option UInt8) := Id.run do
  let b := arg2
  let t6 := arg1
  return Rust.checkedSub b t6

def cases.adaptors.sift (v : (Array UInt8)) (x : UInt8) : ((Array UInt8) × (Array UInt8) × (Array UInt8) × (Option UInt8) × (Option UInt8)) := Id.run do
  let t24 := v.toList
  let t31 := v.toList
  return (((v.toList).filter (cases.adaptors.sift.closure0 x)).toArray, ((v.toList).filterMap (cases.adaptors.sift.closure1 x)).toArray, ((v.toList).flatMap (Vector.toList ∘ (cases.adaptors.sift.closure2 x))).toArray, t24.find? (cases.adaptors.sift.closure3 x), t31.findSome? (cases.adaptors.sift.closure4 x))

def cases.adaptors.filtered.closure0 (arg1 : UInt8) (arg2 : UInt8) : Rust.M UInt8 := do
  let b := arg2
  let t7 := arg1
  let t5 := t7
  return (← b +? t5)

def cases.adaptors.filtered.closure1 (arg1 : Unit) (arg2 : UInt8) : Rust.M Bool := do
  let b := arg2
  unless ¬((2 : UInt8) = (0 : UInt8)) do throw "attempt to calculate the remainder with a divisor of zero"
  return decide ((b % 2) = 0)

def cases.adaptors.filtered (v : (Array UInt8)) (x : UInt8) : Rust.M (Array UInt8) := do
  return (← Rust.run (Rust.lazyFilter (cases.adaptors.filtered.closure1 ()) (Rust.lazyMap (cases.adaptors.filtered.closure0 x) (Rust.lazy (v.toList))))).toArray

def cases.adaptors.any_filtered.closure0 (arg1 : UInt8) (arg2 : UInt8) : Rust.M Bool := do
  let t8 := arg2
  let b := t8
  let t9 := arg1
  let t6 := t9
  return decide ((← b +? t6) > 200)

def cases.adaptors.any_filtered.closure1 (arg1 : Unit) (arg2 : UInt8) : Bool := Id.run do
  let b := arg2
  return decide (b = 0)

def cases.adaptors.any_filtered (v : (Array UInt8)) (x : UInt8) : Rust.M Bool := do
  let t4 := Rust.lazyFilter (cases.adaptors.any_filtered.closure0 x) (Rust.lazy (v.toList))
  return (← Rust.lazyAny (pure ∘ (cases.adaptors.any_filtered.closure1 ())) t4)

def cases.adaptors.find_filter_mapped.closure0 (arg1 : UInt8) (arg2 : UInt8) : Rust.M (Option UInt8) := do
  let b := arg2
  let t8 := arg1
  return Rust.checkedSub (← b +? 1) t8

def cases.adaptors.find_filter_mapped.closure1 (arg1 : Unit) (arg2 : UInt8) : Bool := Id.run do
  let p := arg2
  return decide (p > 100)

def cases.adaptors.find_filter_mapped (v : (Array UInt8)) (x : UInt8) : Rust.M (Option UInt8) := do
  let t4 := Rust.lazyFilterMap (cases.adaptors.find_filter_mapped.closure0 x) (Rust.lazy (v.toList))
  return (← Rust.lazyFind (pure ∘ (cases.adaptors.find_filter_mapped.closure1 ())) t4)

def cases.adaptors.find_mapped.closure0 (arg1 : UInt8) (arg2 : UInt8) : Rust.M (Option UInt8) := do
  let b := arg2
  let t8 := arg1
  let t6 := t8
  return Rust.checkedSub (← b +? t6) (100 : UInt8)

def cases.adaptors.find_mapped (v : (Array UInt8)) (x : UInt8) : Rust.M (Option UInt8) := do
  let t4 := v.toList
  return (← List.findSomeM? (cases.adaptors.find_mapped.closure0 x) t4)

def cases.adaptors.found.closure0 (arg1 : UInt8) (arg2 : UInt8) : Rust.M Bool := do
  let b := arg2
  let t8 := arg1
  let t6 := t8
  return decide ((← b +? t6) = 255)

def cases.adaptors.found (v : (Array UInt8)) (x : UInt8) : Rust.M (Option UInt8) := do
  let t4 := v.toList
  return (← List.findM? (cases.adaptors.found.closure0 x) t4)

def cases.adaptors.flat_runs.closure0 (arg1 : UInt8) (arg2 : UInt8) : Rust.M UInt8 := do
  let b := arg2
  let t7 := arg1
  let t5 := t7
  return (← b +? t5)

def cases.adaptors.flat_runs.closure1 (arg1 : Unit) (b : UInt8) : Rust.M (Vector UInt8 2) := do
  unless ¬((2 : UInt8) = (0 : UInt8)) do throw "attempt to divide by zero"
  return #v[b, b / 2]

def cases.adaptors.flat_runs (v : (Array UInt8)) (x : UInt8) : Rust.M (Array UInt8) := do
  return (← Rust.run (Rust.lazyFlatMap (cases.adaptors.flat_runs.closure1 ()) Vector.toList (Rust.lazyMap (cases.adaptors.flat_runs.closure0 x) (Rust.lazy (v.toList))))).toArray

def cases.adaptors.flat_back.closure0 (arg1 : UInt8) (arg2 : UInt8) : Rust.M (Vector UInt8 2) := do
  let b := arg2
  let t9 := arg1
  let t6 := t9
  return #v[(← b +? t6), b]

def cases.adaptors.flat_back.closure1 (arg1 : UInt8) (arg2 : UInt8) : Rust.M (Vector UInt8 2) := do
  let b := arg2
  let t9 := arg1
  let t7 := t9
  return #v[b, (← b -? t7)]

def cases.adaptors.flat_back (v : (Array UInt8)) (x : UInt8) : Rust.M ((Array UInt8) × (Option UInt8)) := do
  let mut t12 := Rust.lazyRev (Rust.lazyFlatMap (cases.adaptors.flat_back.closure1 x) Vector.toList (Rust.lazy (v.toList)))
  let t3 := (← Rust.run (Rust.lazyRev (Rust.lazyFlatMap (cases.adaptors.flat_back.closure0 x) Vector.toList (Rust.lazy (v.toList))))).toArray
  let r ← Rust.listNextM t12
  t12 := r.1
  let t10 := r.2
  return (t3, t10)

def cases.adaptors.flat_first.closure0 (arg1 : UInt8) (arg2 : UInt8) : Rust.M (Option UInt8) := do
  let b := arg2
  let t8 := arg1
  return Rust.checkedSub (← b +? 1) t8

def cases.adaptors.flat_first (v : (Array UInt8)) (x : UInt8) : Rust.M (Option UInt8) := do
  let mut t4 := Rust.lazyFlatMap pure Option.toList (Rust.lazyMap (cases.adaptors.flat_first.closure0 x) (Rust.lazy (v.toList)))
  let r ← Rust.listNextM t4
  t4 := r.1
  return r.2

def cases.adaptors.flat_inner.closure0.closure0 (arg1 : UInt8) (arg2 : UInt8) : Rust.M UInt8 := do
  let c := arg2
  let t5 := arg1
  return (← c +? t5)

def cases.adaptors.flat_inner.closure0 (arg1 : (Array UInt8)) (arg2 : UInt8) : (List (Rust.Lazy UInt8)) := Id.run do
  let b := arg2
  let t7 := arg1
  return Rust.lazyMap (cases.adaptors.flat_inner.closure0.closure0 b) (Rust.lazy (t7.toList))

def cases.adaptors.flat_inner.closure1.closure0 (arg1 : UInt8) (arg2 : UInt8) : Rust.M UInt8 := do
  let c := arg2
  let t5 := arg1
  return (← c *? t5)

def cases.adaptors.flat_inner.closure1 (arg1 : (Array UInt8)) (arg2 : UInt8) : (List (Rust.Lazy UInt8)) := Id.run do
  let b := arg2
  let t7 := arg1
  return Rust.lazyMap (cases.adaptors.flat_inner.closure1.closure0 b) (Rust.lazy (t7.toList))

def cases.adaptors.flat_inner.closure2 (arg1 : Unit) (c : UInt8) : Bool :=
  decide (c = 0)

def cases.adaptors.flat_inner (v : (Array UInt8)) (w : (Array UInt8)) : Rust.M (UInt64 × Bool) := do
  let t11 := (v.toList).flatMap (cases.adaptors.flat_inner.closure1 w)
  let t3 := (← Rust.run ((v.toList).flatMap (cases.adaptors.flat_inner.closure0 w))).length.toUInt64
  return (t3, (← Rust.lazyAny (pure ∘ (cases.adaptors.flat_inner.closure2 ())) t11))

def cases.adaptors.least.closure0 (arg1 : Unit) (arg2 : UInt8) : Rust.M UInt16 := do
  let b := arg2
  let t4 := b.toUInt16
  return (← t4 *? 200)

def cases.adaptors.least.closure1 (arg1 : UInt8) (arg2 : UInt8) : UInt8 := Id.run do
  let b := arg2
  let t6 := arg1
  return b ^^^ t6

def cases.adaptors.least.closure2 (arg1 : Unit) (arg2 : UInt8) : Rust.M UInt8 := do
  let b := arg2
  unless ¬((4 : UInt8) = (0 : UInt8)) do throw "attempt to calculate the remainder with a divisor of zero"
  return b % 4

def cases.adaptors.least (v : (Array UInt8)) (x : UInt8) : Rust.M (UInt8 × UInt16 × (Option UInt8) × (Option UInt8)) := do
  let t3 := (← Rust.sum (v.toList))
  let t6 := (← Rust.lazyFold (· +? ·) (Rust.Scalar.ofInt 0) (Rust.lazyMap (cases.adaptors.least.closure0 ()) (Rust.lazy (v.toList))))
  return (t3, t6, Rust.minByKey id ((v.toList).map (cases.adaptors.least.closure1 x)), (← Rust.lazyMinByKey (cases.adaptors.least.closure2 ()) (Rust.lazy (v.toList))))

def cases.adaptors.sum_lazy.closure0 (arg1 : UInt8) (arg2 : UInt8) : Rust.M UInt8 := do
  let b := arg2
  let t7 := arg1
  let t5 := t7
  return (← b -? t5)

def cases.adaptors.sum_lazy (v : (Array UInt8)) (x : UInt8) : Rust.M UInt8 := do
  return (← Rust.lazyFold (· +? ·) (Rust.Scalar.ofInt 0) (Rust.lazyMap (cases.adaptors.sum_lazy.closure0 x) (Rust.lazy (v.toList))))

def cases.adaptors.least_lazy.closure0 (arg1 : UInt8) (arg2 : UInt8) : Rust.M UInt8 := do
  let b := arg2
  let t7 := arg1
  let t5 := t7
  return (← b -? t5)

def cases.adaptors.least_lazy.closure1 (arg1 : Unit) (arg2 : UInt8) : Rust.M (UInt8 × UInt8) := do
  let b := arg2
  let t4 := (← b *? 3)
  unless ¬((50 : UInt8) = (0 : UInt8)) do throw "attempt to divide by zero"
  return (t4, b / 50)

def cases.adaptors.least_lazy (v : (Array UInt8)) (x : UInt8) : Rust.M (Option UInt8) := do
  return (← Rust.lazyMinByKey (cases.adaptors.least_lazy.closure1 ()) (Rust.lazyMap (cases.adaptors.least_lazy.closure0 x) (Rust.lazy (v.toList))))

def cases.adaptors.sources.closure0 (arg1 : Unit) (i : UInt8) : Rust.M UInt8 := do
  unless ¬((2 : UInt8) = (0 : UInt8)) do throw "attempt to divide by zero"
  return i / 2

def cases.adaptors.sources.closure1 (arg1 : Unit) (arg2 : UInt8) : Rust.M Bool := do
  let i := arg2
  unless ¬((3 : UInt8) = (0 : UInt8)) do throw "attempt to calculate the remainder with a divisor of zero"
  return decide ((i % 3) = 0)

def cases.adaptors.sources.closure2 (arg1 : (Rust.BTreeMap UInt8 UInt16)) (i : UInt8) : (Option UInt16) := Id.run do
  let t7 := arg1
  let t6 := i
  return t7.get t6

def cases.adaptors.sources (m : (Rust.BTreeMap UInt8 UInt16)) (a : UInt8) (b : UInt8) : Rust.M ((Array UInt8) × (Array UInt8) × (Array UInt16) × UInt64) := do
  let t4 := (← Rust.run ((Rust.lazy [a]) ++ (Rust.lazyMap (cases.adaptors.sources.closure0 ()) (Rust.lazy (Rust.rangeItems (a, b)))))).toArray
  let t13 := (← Rust.run (Rust.lazyRev (Rust.lazyFilter (cases.adaptors.sources.closure1 ()) (Rust.lazy (Rust.rangeInclusiveItems (a, b, false)))))).toArray
  return (t4, t13, ((Rust.rangeInclusiveItems ((0 : UInt8), a, false)).filterMap (cases.adaptors.sources.closure2 m)).toArray, (← Rust.Iter.fold (fun n _ => pure (n + 1)) (0 : UInt64) (Rust.Iter.mk ({ x0 := a } : cases.text.Countdown) (pure ∘ (cases.text.Countdown.Iterator.next)))))

def cases.adaptors.gather.closure0 (arg1 : Unit) (arg2 : UInt8) : Rust.M UInt8 := do
  let b := arg2
  unless ¬((2 : UInt8) = (0 : UInt8)) do throw "attempt to divide by zero"
  return b / 2

def cases.adaptors.gather.closure1 (arg1 : Unit) (arg2 : UInt8) : Rust.M UInt8 := do
  let b := arg2
  return (← b +? 1)

def cases.adaptors.gather.closure2 (arg1 : Unit) (arg2 : UInt8) : Rust.M UInt8 := do
  let b := arg2
  return (← b *? 2)

def cases.adaptors.gather.closure3 (arg1 : Unit) (arg2 : UInt8) : Rust.M UInt8 := do
  let b := arg2
  unless ¬((5 : UInt8) = (0 : UInt8)) do throw "attempt to calculate the remainder with a divisor of zero"
  return b % 5

def cases.adaptors.gather (v : (Array UInt8)) (s : (Rust.BTreeSet UInt8)) (ms : (Array (Rust.BTreeMap UInt8 UInt16))) : Rust.M ((Rust.BTreeSet UInt8) × (Rust.BTreeSet UInt8) × (Array UInt8) × (Array UInt64) × ((Array UInt8) × (Array UInt16) × Bool)) := do
  let mut t := Rust.BTreeSet.ofList #v[(UInt64.ofNat v.size).toUInt8, (7 : UInt8), (7 : UInt8)].toList
  t := t.extend (← Rust.run (Rust.lazyMap (cases.adaptors.gather.closure0 ()) (Rust.lazy (v.toList))))
  t := t.extend (← Rust.run (Rust.lazyMap (cases.adaptors.gather.closure1 ()) (Rust.lazy (v.toList))))
  let mut u := (#[] : (Array UInt8))
  u := u ++ (← Rust.run (Rust.lazyMap (cases.adaptors.gather.closure2 ()) (Rust.lazy (v.toList)))).toArray
  u := u ++ (s.items).toArray
  return (t, Rust.BTreeSet.ofList (← Rust.run (Rust.lazyMap (cases.adaptors.gather.closure3 ()) (Rust.lazy (v.toList)))), u, ((ms.toList).map Rust.BTreeMap.len).toArray, (((ms.toList).flatMap Rust.BTreeMap.keys).toArray, ((ms.toList).flatMap Rust.BTreeMap.values).toArray, Option.any Rust.BTreeMap.isEmpty (ms[0]?)))

def cases.adaptors.peeked.closure0 (arg1 : UInt8) (arg2 : UInt8) : Bool := Id.run do
  let b := arg2
  let t6 := arg1
  return decide (b ≠ t6)

def cases.adaptors.peeked (v : (Array UInt8)) (x : UInt8) : ((Option UInt8) × (Array UInt8)) := Id.run do
  let mut it := (v.toList).filter (cases.adaptors.peeked.closure0 x)
  let r := Rust.listPeek it
  it := r.1
  let t11 := r.2
  let first := t11
  return (first, it.toArray)

def cases.adaptors.peeked_lazy.closure0 (arg1 : UInt8) (arg2 : UInt8) : Rust.M UInt8 := do
  let b := arg2
  let t7 := arg1
  let t5 := t7
  return (← b +? t5)

def cases.adaptors.peeked_lazy (v : (Array UInt8)) (x : UInt8) : Rust.M (Option UInt8) := do
  let mut it := Rust.lazyMap (cases.adaptors.peeked_lazy.closure0 x) (Rust.lazy (v.toList))
  let r ← Rust.lazyPeek it
  it := r.1
  let t9 := r.2
  return t9

def cases.adaptors.peeked_rest.closure0 (arg1 : UInt8) (arg2 : UInt8) : Rust.M UInt8 := do
  let b := arg2
  let t7 := arg1
  let t5 := t7
  return (← b +? t5)

def cases.adaptors.peeked_rest (v : (Array UInt8)) (x : UInt8) : Rust.M ((Option UInt8) × (Array UInt8)) := do
  let mut it := Rust.lazyMap (cases.adaptors.peeked_rest.closure0 x) (Rust.lazy (v.toList))
  let r ← Rust.lazyPeek it
  it := r.1
  let t10 := r.2
  let first := t10
  return (first, (← Rust.run it).toArray)

def cases.adaptors.evens.closure0 (arg1 : Unit) (arg2 : UInt8) : Rust.M Bool := do
  let i := arg2
  unless ¬((2 : UInt8) = (0 : UInt8)) do throw "attempt to calculate the remainder with a divisor of zero"
  return decide ((i % 2) = 0)

def cases.adaptors.evens (r : (UInt8 × UInt8 × Bool)) : Rust.M UInt64 := do
  return (← Rust.run (Rust.lazyFilter (cases.adaptors.evens.closure0 ()) (Rust.lazy (Rust.rangeInclusiveItems r)))).length.toUInt64

def cases.adaptors.Fall.Iterator.next (self : cases.adaptors.Fall) : Rust.M ((Option UInt8) × cases.adaptors.Fall) := do
  let mut self := self
  if self.left = 0 then
    return ((none : (Option UInt8)), self)
  else
    let t6 := self.step.toUInt16
    self := { self with left := (← self.left -? t6) }
    return ((some self.step : (Option UInt8)), self)

def cases.adaptors.fall_sum (left : UInt16) (step : UInt8) : Rust.M UInt8 := do
  return (← Rust.Iter.fold (· +? ·) (Rust.Scalar.ofInt 0) (Rust.Iter.mk ({ left := left, step := step } : cases.adaptors.Fall) (cases.adaptors.Fall.Iterator.next)))

def cases.adaptors.fall_least.closure0 (arg1 : UInt8) (arg2 : UInt8) : Rust.M UInt8 := do
  let b := arg2
  let t7 := arg1
  let t5 := t7
  return (← b +? t5)

def cases.adaptors.fall_least (left : UInt16) (step : UInt8) (x : UInt8) : Rust.M (Option UInt8) := do
  return (← Rust.Iter.minByKey (cases.adaptors.fall_least.closure0 x) (Rust.Iter.mk ({ left := left, step := step } : cases.adaptors.Fall) (cases.adaptors.Fall.Iterator.next)))

def cases.adaptors.fall_min (left : UInt16) (step : UInt8) : Rust.M ((Option UInt8) × UInt64) := do
  let t3 := (← Rust.Iter.minByKey pure (Rust.Iter.mk ({ left := left, step := step } : cases.adaptors.Fall) (cases.adaptors.Fall.Iterator.next)))
  return (t3, (← Rust.Iter.fold (fun n _ => pure (n + 1)) (0 : UInt64) (Rust.Iter.mk ({ left := left, step := step } : cases.adaptors.Fall) (cases.adaptors.Fall.Iterator.next))))

def cases.adaptors.first_range.closure0 (arg1 : Unit) (r : (UInt64 × UInt64)) : UInt64 :=
  r.1

def cases.adaptors.first_range (rs : (Array (UInt64 × UInt64))) : (Option UInt64) := Id.run do
  let mut t4 := rs.toList
  let r := Rust.listNext t4
  t4 := r.1
  let t2 := r.2
  return t2.map (cases.adaptors.first_range.closure0 ())

def cases.adaptors.Kept.Clone.clone (self : cases.adaptors.Kept) : cases.adaptors.Kept :=
  ({ x0 := (0 : UInt8) } : cases.adaptors.Kept)

def cases.adaptors.held.closure0 (arg1 : Unit) (k : cases.adaptors.Kept) : UInt8 := Id.run do
  let t3 := k
  return t3.x0

def cases.adaptors.held (v : (Array cases.adaptors.Kept)) (x : cases.adaptors.Kept) : (Array UInt8) := Id.run do
  let mut r := (v.toList).toArray
  r := r ++ [x].toArray
  let t13 := r
  return ((t13.toList).map (cases.adaptors.held.closure0 ())).toArray

def cases.options.chained.closure0 (arg1 : UInt8) (a : UInt8) : (Option UInt8) := Id.run do
  let t5 := arg1
  return Rust.checkedAdd a t5

def cases.options.chained.closure1 (arg1 : UInt8) (a : UInt8) : Bool := Id.run do
  let t5 := arg1
  return decide (a > t5)

def cases.options.chained.closure2 (arg1 : Unit) (a : UInt8) : Rust.M UInt16 := do
  let t3 := a.toUInt16
  return (← t3 *? 3)

def cases.options.chained.closure3 (arg1 : (Option UInt8)) : (Option UInt8) := Id.run do
  let t2 := arg1
  return t2

def cases.options.chained.closure4 (arg1 : UInt8) : Rust.M UInt8 := do
  let t4 := arg1
  let t2 := t4
  unless ¬((2 : UInt8) = (0 : UInt8)) do throw "attempt to divide by zero"
  return t2 / 2

def cases.options.chained (o : (Option UInt8)) (p : (Option UInt8)) (x : UInt8) : Rust.M ((Option UInt8) × Bool × UInt16 × (Option UInt8) × (Option UInt8)) := do
  let t12 := (← Rust.mapOrM o (7 : UInt16) (cases.options.chained.closure2 ()))
  return (o.bind (cases.options.chained.closure0 x), Option.all (cases.options.chained.closure1 x) o, t12, o.orElse (fun _ => (cases.options.chained.closure3 p)), (← Rust.thenM (decide (x > 9)) (fun _ => (cases.options.chained.closure4 x))))

def cases.options.chained_panics.closure4 (arg1 : UInt8) : Rust.M UInt8 := do
  let t4 := arg1
  let t2 := t4
  return (← t2 +? 200)

def cases.options.chained_panics.closure3.closure0 (arg1 : UInt8) (b : UInt8) : Rust.M UInt8 := do
  let t6 := arg1
  let t4 := t6
  return (← b +? t4)

def cases.options.chained_panics.closure3 (arg1 : ((Option UInt8) × UInt8)) : Rust.M (Option UInt8) := do
  let t5 := arg1.1
  let t6 := arg1.2
  return (← Rust.mapM t5 (cases.options.chained_panics.closure3.closure0 t6))

def cases.options.chained_panics.closure2 (arg1 : UInt8) (a : UInt8) : Rust.M UInt8 := do
  let t6 := arg1
  let t4 := t6
  return (← a +? t4)

def cases.options.chained_panics.closure1 (arg1 : UInt8) (a : UInt8) : Rust.M Bool := do
  let t7 := arg1
  let t5 := t7
  return decide ((← a +? t5) > 9)

def cases.options.chained_panics.closure0 (arg1 : UInt8) (a : UInt8) : Rust.M (Option UInt8) := do
  let t7 := arg1
  let t5 := t7
  return (some (← a +? t5) : (Option UInt8))

def cases.options.chained_panics (o : (Option UInt8)) (p : (Option UInt8)) (x : UInt8) (op : UInt8) : Rust.M (Option UInt8) := do
  unless ¬((5 : UInt8) = (0 : UInt8)) do throw "attempt to calculate the remainder with a divisor of zero"
  if (op % 5) = 0 then
    return (← Rust.bindM o (cases.options.chained_panics.closure0 x))
  else if (op % 5) = 1 then
    return (some (if (← Rust.isNoneOrM o (cases.options.chained_panics.closure1 x)) then (1 : UInt8) else 0) : (Option UInt8))
  else if (op % 5) = 2 then
    return (some (← Rust.mapOrM o x (cases.options.chained_panics.closure2 x)) : (Option UInt8))
  else if (op % 5) = 3 then
    return (← Rust.orElseM o (fun _ => (cases.options.chained_panics.closure3 (p, x))))
  else
    return (← Rust.thenM (decide (x > 9)) (fun _ => (cases.options.chained_panics.closure4 x)))

def cases.options.nested.closure0 (arg1 : Unit) (i : (Option UInt8)) : (Option UInt8) :=
  i

def cases.options.nested (o : (Option (Option UInt8))) : (Bool × (Option UInt8) × (Option UInt8)) := Id.run do
  let first := o.bind (cases.options.nested.closure0 ())
  return (Option.all Option.isSome o, o.bind id, first)

def cases.options.made_then.closure0 (arg1 : UInt8) : UInt8 :=
  arg1

def cases.options.made_then (b : Bool) (ready : Bool) (n : UInt8) : Rust.M (Option UInt8) := do
  let arg := (← Rust.expect (if ready then some n else none) "called `Option::unwrap()` on a `None` value")
  return if b then some (cases.options.made_then.closure0 arg) else none

def cases.options.made_or_else.closure0 (arg1 : UInt8) : (Option UInt8) :=
  (some arg1 : (Option UInt8))

def cases.options.made_or_else (o : (Option UInt8)) (ready : Bool) (n : UInt8) : Rust.M (Option UInt8) := do
  let arg := (← Rust.expect (if ready then some n else none) "called `Option::unwrap()` on a `None` value")
  return o.orElse (fun _ => (cases.options.made_or_else.closure0 arg))

def cases.options.paired.closure0 (arg1 : UInt8) (a : UInt8) : Bool := Id.run do
  let t5 := arg1
  return decide (a > t5)

def cases.options.paired.closure1 (arg1 : UInt8) (arg2 : (Option UInt8)) : Bool := Id.run do
  let t4 := arg1
  return decide (t4 > 5)

def cases.options.paired (o : (Option UInt8)) (p : (Option UInt8)) (x : UInt8) : ((Option UInt8) × (Option (UInt8 × UInt8)) × (Option UInt8)) :=
  (o.filter (cases.options.paired.closure0 x), Rust.zip o p, ((some o : (Option (Option UInt8))).filter (cases.options.paired.closure1 x)).join)

def cases.options.filter_panics.closure0 (arg1 : UInt8) (a : UInt8) : Rust.M Bool := do
  let t6 := arg1
  return decide ((← a +? t6) > 100)

def cases.options.filter_panics (o : (Option UInt8)) (x : UInt8) : Rust.M (Option UInt8) := do
  return (← Rust.filterM o (cases.options.filter_panics.closure0 x))

def cases.options.positions.closure0 (arg1 : UInt8) (a : UInt8) : Bool := Id.run do
  let t5 := arg1
  return decide (a = t5)

def cases.options.positions.closure1 (arg1 : UInt8) (a : UInt8) : Rust.M Bool := do
  let t6 := arg1
  return decide ((← a +? t6) > 200)

def cases.options.positions.closure2 (arg1 : UInt8) (a : UInt8) : Rust.M (Vector UInt8 2) := do
  let t7 := arg1
  return #v[a, (← a +? t7)]

def cases.options.positions.closure3 (arg1 : Unit) (a : UInt8) : Bool :=
  decide (a > 200)

def cases.options.positions (v : (Array UInt8)) (x : UInt8) (op : UInt8) : Rust.M (Option UInt64) := do
  unless ¬((3 : UInt8) = (0 : UInt8)) do throw "attempt to calculate the remainder with a divisor of zero"
  if (op % 3) = 0 then
    let t8 := v.toList
    return (t8.findIdx? (cases.options.positions.closure0 x)).map Nat.toUInt64
  else if (op % 3) = 1 then
    let t13 := v.toList
    return (← Rust.lazyPosition (cases.options.positions.closure1 x) (Rust.lazy t13))
  else
    let t18 := Rust.lazyFlatMap (cases.options.positions.closure2 x) Vector.toList (Rust.lazy (v.toList))
    return (← Rust.lazyPosition (pure ∘ (cases.options.positions.closure3 ())) t18)

def cases.options.kept.closure0 (arg1 : UInt8) (a : UInt8) : Bool := Id.run do
  let t5 := arg1
  return decide (a ≠ t5)

def cases.options.kept.closure1 (arg1 : UInt8) (a : UInt8) : Rust.M Bool := do
  let t6 := arg1
  return decide ((← a +? t6) > 100)

def cases.options.kept (v : (Array UInt8)) (w : (Array UInt8)) (s : (Rust.BTreeSet UInt8)) (x : UInt8) : Rust.M ((Array UInt8) × Bool × Bool × (Option UInt8)) := do
  let mut v := v
  v := v.filter (cases.options.kept.closure0 x)
  let empty := v.isEmpty
  if x = 3 then
    v := (← v.filterM (cases.options.kept.closure1 x))
  let t26 := x
  return (v, empty, w.isEmpty, s.get t26)

def cases.options.distinct.closure0 (arg1 : (Rust.BTreeSet UInt8)) (arg2 : (UInt8 × UInt8)) : (Bool × (Rust.BTreeSet UInt8)) := Id.run do
  let mut arg1 := arg1
  let a := arg2.1
  let b := arg2.2
  if b < 200 then
    let r := Rust.BTreeSet.insert arg1 a
    arg1 := r.1
    return (r.2, arg1)
  else
    return (false, arg1)

def cases.options.distinct.closure1 (arg1 : (UInt8 × UInt8)) (arg2 : (UInt8 × UInt8)) : Rust.M (Bool × (UInt8 × UInt8)) := do
  let mut arg1 := arg1
  let a := arg2.1
  arg1 := ((← arg1.1 +? 1), arg1.2)
  if a = arg1.2 then
    return ((decide (arg1.1 > 1)), arg1)
  else
    return (false, arg1)

def cases.options.distinct.closure2 (arg1 : Unit) (arg2 : (UInt8 × UInt8)) : Rust.M UInt8 := do
  let a := arg2.1
  let b := arg2.2
  return (← a +? b)

def cases.options.distinct.closure3 (arg1 : (UInt8 × UInt8)) (s : UInt8) : Rust.M (Bool × (UInt8 × UInt8)) := do
  let mut arg1 := arg1
  arg1 := ((← arg1.1 +? s), arg1.2)
  let t10 := arg1.2
  return (decide (s = t10), arg1)

def cases.options.distinct (v : (Array (UInt8 × UInt8))) (x : UInt8) : Rust.M (Bool × UInt64 × Bool × Bool × UInt8) := do
  let mut seen := (Rust.BTreeSet.empty : (Rust.BTreeSet UInt8))
  let t6 := v.toList
  let r := Rust.allState (cases.options.distinct.closure0) seen t6
  seen := r.2
  let fresh := r.1
  let n : UInt8 := 0
  let t13 := v.toList
  let r1 ← Rust.anyStateM (cases.options.distinct.closure1) (n, x) t13
  let found := r1.1
  let mut hits : UInt8 := 0
  let t19 := Rust.lazyMap (cases.options.distinct.closure2 ()) (Rust.lazy (v.toList))
  let r2 ← Rust.lazyAnyState (cases.options.distinct.closure3) (hits, x) t19
  hits := r2.2.1
  let summed := r2.1
  return (fresh, seen.len, found, summed, hits)

def cases.calls.direct.closure0 (arg1 : UInt8) (x : UInt8) (y : UInt8) : Rust.M Bool := do
  let t6 := y
  let t9 := arg1
  return decide ((← x +? t6) > t9)

def cases.calls.direct.closure1 (arg1 : (UInt8 × UInt8)) (x : UInt8) : Rust.M Bool := do
  let t8 := arg1.1
  let t9 := arg1.2
  let t7 := t9
  return (← cases.calls.direct.closure0 t8 x t7)

def cases.calls.direct.closure2.closure0 (arg1 : Unit) (f : UInt8) : Rust.M UInt8 := do
  return (← f +? 1)

def cases.calls.direct.closure2 (arg1 : (Option UInt8)) : Rust.M UInt8 := do
  let t4 := arg1
  return (← Rust.mapOrM t4 (0 : UInt8) (cases.calls.direct.closure2.closure0 ()))

def cases.calls.direct.closure3 (arg1 : (UInt8 × UInt8)) (x : UInt8) : Rust.M Bool := do
  let t6 := arg1
  let t7 := x
  return (← cases.calls.direct.closure1 t6 t7)

def cases.calls.direct (v : (Array UInt8)) (a : UInt8) (b : UInt8) : Rust.M (Bool × UInt8 × UInt64) := do
  unless ¬((2 : UInt8) = (0 : UInt8)) do throw "attempt to divide by zero"
  let c := b / 2
  let above := c
  let near := (above, a)
  let first := v[0]?
  let thunk := first
  let t23 := a
  let d := (← cases.calls.direct.closure0 above b t23)
  let mut made : UInt8 := default
  if d then
    made := (← cases.calls.direct.closure2 thunk)
  else
    made := (0 : UInt8)
  let t31 := b
  let t26 := (← cases.calls.direct.closure0 above a t31)
  return (t26, made, (← Rust.run (Rust.lazyFilter (cases.calls.direct.closure3 near) (Rust.lazy (v.toList)))).length.toUInt64)

def cases.calls.bumped.closure0 (arg1 : Unit) (n : UInt8) (k : UInt8) : Rust.M (UInt8 × UInt8) := do
  let mut n := n
  n := (← n +? k)
  return (n, n)

def cases.calls.bumped.closure1 (arg1 : Unit) (h : cases.calls.Held) : cases.calls.Held := Id.run do
  let mut h := h
  h := { h with seen := h.seen.push h.n }
  return h

def cases.calls.bumped (x : UInt8) (h : cases.calls.Held) (m : (Rust.BTreeMap UInt8 UInt8)) (k : UInt8) («by» : UInt8) : Rust.M (UInt8 × cases.calls.Held × (Rust.BTreeMap UInt8 UInt8) × UInt8) := do
  let mut x := x
  let mut h := h
  let mut m := m
  let bump := ()
  let r1 ← cases.calls.bumped.closure0 bump x «by»
  let r := r1.1
  x := r1.2
  let push := ()
  let r2 := cases.calls.bumped.closure1 push h
  h := r2
  let r3 ← cases.calls.bumped.closure0 bump h.n (1 : UInt8)
  h := { h with n := r3.2 }
  let t28 := k
  let t25 := m.get t28
  match t25 with
  | some t25_0 =>
    let r4 ← cases.calls.bumped.closure0 bump (m.valueAt t28) «by»
    m := m.setAt t28 r4.2
  | none =>
    pure ()
  return (x, h, m, r)

def cases.calls.unhold.closure0 (arg1 : (UInt8 → cases.calls.Held → Rust.M cases.calls.Held)) (j : UInt8) (h : cases.calls.Held) : Rust.M (Bool × cases.calls.Held) := do
  let mut h := h
  let t10 := arg1
  let r ← t10 j h
  h := r
  return (decide (h.n ≠ 0), h)

def cases.calls.unhold (m : (Rust.BTreeMap UInt8 cases.calls.Held)) (k : UInt8) (release : (UInt8 → cases.calls.Held → Rust.M cases.calls.Held)) : Rust.M (Bool × (Rust.BTreeMap UInt8 cases.calls.Held)) := do
  let mut m := m
  m := (← Rust.BTreeMap.retainM m (cases.calls.unhold.closure0 release))
  let t11 := k
  let t8 := m.get t11
  match t8 with
  | none =>
    return (false, m)
  | some t8_0 =>
    let r ← release k (m.valueAt t11)
    m := m.setAt t11 r
    return (true, m)

def cases.calls.cleared (arg1 : UInt8) (h : cases.calls.Held) : cases.calls.Held := Id.run do
  let mut h := h
  h := { h with n := (0 : UInt8) }
  return h

def cases.calls.released.closure0 (arg1 : UInt8) (j : UInt8) (h : cases.calls.Held) : cases.calls.Held := Id.run do
  let mut h := h
  let t9 := arg1
  if j ≥ t9 then
    h := { h with n := Rust.saturatingSub h.n 1 }
    return h
  else
    return h

def cases.calls.released.closure1 (arg1 : UInt8) (j : UInt8) (h : cases.calls.Held) : Rust.M cases.calls.Held := do
  let mut h := h
  let t9 := arg1
  let t6 := t9
  let t4 := (← j *? t6)
  h := { h with n := (← h.n +? t4) }
  return h

def cases.calls.released (m : (Rust.BTreeMap UInt8 cases.calls.Held)) (k : UInt8) («by» : UInt8) : Rust.M ((Rust.BTreeMap UInt8 cases.calls.Held) × Bool × Bool × Bool) := do
  let mut m := m
  let r ← cases.calls.unhold m k (fun a₁ a₂ => do pure ((cases.calls.released.closure0 «by») a₁ a₂))
  let a := r.1
  m := r.2
  let r1 ← cases.calls.unhold m k (cases.calls.released.closure1 «by»)
  let b := r1.1
  m := r1.2
  let r2 ← cases.calls.unhold m «by» (fun a₁ a₂ => do pure ((cases.calls.cleared) a₁ a₂))
  let c := r2.1
  m := r2.2
  return (m, a, b, c)

def cases.calls.again (g : (UInt8 → Rust.M UInt8)) (x : UInt8) : Rust.M UInt8 := do
  return (← g (← g x))

def cases.calls.twice (f : (UInt8 → Rust.M UInt8)) (x : UInt8) : Rust.M UInt8 := do
  let t5 := f
  let t3 := (← cases.calls.again t5 x)
  let t7 := (← f x)
  return (← t3 +? t7)

def cases.calls.made (make : (Unit → Rust.M UInt8)) (n : UInt8) : Rust.M UInt8 := do
  if n > 3 then
    let t5 := (← make ())
    return (← t5 +? n)
  else
    return n

def cases.calls.halved (x : UInt8) : Rust.M UInt8 := do
  unless ¬((2 : UInt8) = (0 : UInt8)) do throw "attempt to divide by zero"
  return x / 2

def cases.calls.applied.closure0 (arg1 : UInt8) (y : UInt8) : Rust.M UInt8 := do
  unless ¬((2 : UInt8) = (0 : UInt8)) do throw "attempt to divide by zero"
  let t3 := y / 2
  let t8 := arg1
  let t6 := t8
  return (← t3 +? t6)

def cases.calls.applied.closure1 (arg1 : UInt8) : Rust.M UInt8 := do
  let t4 := arg1
  let t2 := t4
  return (← t2 *? 2)

def cases.calls.applied.closure2 (arg1 : UInt8) : Rust.M UInt8 := do
  let t4 := arg1
  let t2 := t4
  unless ¬((3 : UInt8) = (0 : UInt8)) do throw "attempt to divide by zero"
  return t2 / 3

def cases.calls.applied (x : UInt8) (k : UInt8) : Rust.M (UInt8 × UInt8 × UInt8 × UInt8) := do
  let t3 := (← cases.calls.twice (cases.calls.applied.closure0 k) x)
  let t7 := (← cases.calls.twice (cases.calls.halved) x)
  let t9 := (← cases.calls.made (fun _ => (cases.calls.applied.closure1 x)) k)
  return (t3, t7, t9, (← cases.calls.made (fun _ => (cases.calls.applied.closure2 k)) x))

def cases.calls.run {R : Type} [Inhabited R] (f : (UInt8 → Rust.M (R × UInt8))) (x : UInt8) : Rust.M (R × UInt8) := do
  let mut y := x
  let r1 ← f y
  let r := r1.1
  y := r1.2
  return (r, y)

def cases.calls.wrapped (f : ((cases.calls.Wrap UInt8) → Rust.M UInt8)) (x : UInt8) : Rust.M UInt8 := do
  return (← f ({ x0 := x } : (cases.calls.Wrap UInt8)))

def cases.calls.adapted.closure0 (arg1 : UInt8) (y : UInt8) : Rust.M UInt8 := do
  let t6 := arg1
  let t4 := t6
  return (← y +? t4)

def cases.calls.adapted.closure1 (arg1 : UInt8) (y : UInt8) : Rust.M UInt8 := do
  let mut y := y
  let t7 := arg1
  let t4 := t7
  unless ¬((2 : UInt8) = (0 : UInt8)) do throw "attempt to divide by zero"
  let t3 := t4 / 2
  y := (← t3 +? 1)
  return y

def cases.calls.adapted.closure2 (arg1 : UInt8) (y : UInt8) : Rust.M (UInt8 × UInt8) := do
  let mut y := y
  let t7 := arg1
  let t3 := t7
  y := (← y +? t3)
  let t5 := y
  unless ¬((2 : UInt8) = (0 : UInt8)) do throw "attempt to divide by zero"
  return (t5 / 2, y)

def cases.calls.adapted.closure3 (arg1 : UInt8) (w : (cases.calls.Wrap UInt8)) : Rust.M UInt8 := do
  let t4 := w.x0
  unless ¬((2 : UInt8) = (0 : UInt8)) do throw "attempt to divide by zero"
  let t3 := t4 / 2
  let t8 := arg1
  let t6 := t8
  return (← t3 +? t6)

def cases.calls.adapted (x : UInt8) (k : UInt8) : Rust.M (UInt8 × (UInt8 × UInt8) × UInt8 × UInt8) := do
  let inc := k
  let t6 := (← cases.calls.run (fun a₁ => do pure ((), (← (cases.calls.adapted.closure1 k) a₁))) x)
  let set := t6.2
  let added := (← cases.calls.run (cases.calls.adapted.closure2 k) x)
  let t18 := inc
  let t16 := (← cases.calls.again (cases.calls.adapted.closure0 t18) x)
  return (set, added, t16, (← cases.calls.wrapped (cases.calls.adapted.closure3 k) x))

def cases.calls.echo {R : Type} [Inhabited R] (x : UInt8) (r : R) : Rust.M (R × UInt8) := do
  let mut x := x
  x := (← x +? 1)
  return (r, x)

def cases.calls.relay {R : Type} [Inhabited R] (f : (UInt8 → R → Rust.M (R × UInt8))) (x : UInt8) (r : R) : Rust.M (R × UInt8) := do
  let mut y := x
  let r2 ← f y r
  let r1 := r2.1
  y := r2.2
  return (r1, y)

def cases.calls.poke (f : (UInt8 → Unit → Rust.M UInt8)) (x : UInt8) : Rust.M UInt8 := do
  let mut y := x
  let r ← f y ()
  y := r
  return y

def cases.calls.forward (g : (UInt8 → Rust.M UInt8)) (x : UInt8) : Rust.M UInt8 := do
  let t3 := (← cases.calls.run (fun a₁ => do pure ((), (← g a₁))) x)
  return t3.2

def cases.calls.layouts.closure0 (arg1 : UInt8) (y : UInt8) : Rust.M UInt8 := do
  let mut y := y
  let t5 := arg1
  let t3 := t5
  y := (← y +? t3)
  return y

def cases.calls.layouts (x : UInt8) (k : UInt8) : Rust.M (UInt8 × (UInt8 × UInt8) × UInt8 × UInt8) := do
  let t3 := (← cases.calls.poke (fun a₁ a₂ => do pure (← (cases.calls.echo) a₁ a₂).2) x)
  let t5 := (← cases.calls.relay (cases.calls.echo) x k)
  let t9 := (← cases.calls.relay (cases.calls.echo) k ())
  return (t3, t5, t9.2, (← cases.calls.forward (cases.calls.layouts.closure0 k) x))

def cases.calls.checked {T : Type} [Inhabited T] (t : T) (n : UInt8) : Rust.M T := do
  let m := (← n +? 1)
  if m > 1 then
    return t
  else
    return t

def cases.calls.skip {R : Type} [Inhabited R] (_f : (UInt8 → Rust.M (R × UInt8))) : UInt8 :=
  (7 : UInt8)

def cases.calls.forwarded (g : (UInt8 → Rust.M UInt8)) (n : UInt8) : Rust.M UInt8 := do
  let arg := (← cases.calls.checked g n)
  return cases.calls.skip (fun a₁ => do pure ((), (← arg a₁)))

def cases.calls.guarded.closure0 (arg1 : UInt8) (y : UInt8) : Rust.M UInt8 := do
  let mut y := y
  let t5 := arg1
  let t3 := t5
  y := (← y +? t3)
  return y

def cases.calls.guarded (n : UInt8) (k : UInt8) : Rust.M UInt8 := do
  return (← cases.calls.forwarded (cases.calls.guarded.closure0 k) n)

def cases.calls.same {F : Type} [Inhabited F] [DecidableEq F] (a : F) (b : F) : Bool :=
  decide (a = b)

def cases.calls.keep {F : Type} [Inhabited F] (_f : F) : Unit :=
  ()

def cases.steps.first.closure0 (arg1 : Unit) (x : UInt64) : UInt64 :=
  x ^^^ 1

def cases.steps.first (n : UInt64) : Rust.M (Option UInt64) := do
  let mut t3 := Rust.Steps.lazyMap (pure ∘ (cases.steps.first.closure0 ())) (Rust.Steps.ofRange ((0 : UInt64), n))
  let r ← Rust.Steps.listNextM t3
  t3 := r.1
  return r.2

def cases.steps.sum.closure0 (arg1 : Unit) (arg2 : UInt64) : UInt8 :=
  (255 : UInt8)

def cases.steps.sum (n : UInt64) : Rust.M UInt8 := do
  return (← Rust.Steps.lazyFold (· +? ·) (Rust.Scalar.ofInt 0) (Rust.Steps.lazyMap (pure ∘ (cases.steps.sum.closure0 ())) (Rust.Steps.ofRange ((0 : UInt64), n))))

def cases.steps.item (i : UInt64) (x : UInt8) : Rust.M UInt8 := do
  let mut past : UInt8 := default
  if i > 255 then
    past := (255 : UInt8)
  else
    past := (0 : UInt8)
  let t8 := (i.toUInt8) ^^^ x
  unless ¬((2 : UInt8) = (0 : UInt8)) do throw "attempt to divide by zero"
  let t7 := t8 / 2
  let t6 := (← t7 +? 1)
  let t14 := past
  return (← t6 +? t14)

def cases.steps.heads.closure0 (arg1 : UInt8) (i : UInt64) : Rust.M (Option UInt8) := do
  unless ¬((3 : UInt64) = (0 : UInt64)) do throw "attempt to calculate the remainder with a divisor of zero"
  if (i % 3) ≠ 0 then
    return (some (← cases.steps.item i arg1) : (Option UInt8))
  else
    return (none : (Option UInt8))

def cases.steps.heads (n : UInt64) (x : UInt8) : (Rust.Steps UInt8) :=
  Rust.Steps.lazyFilterMap (cases.steps.heads.closure0 x) (Rust.Steps.ofRangeInclusive ((0 : UInt64), n, false))

def cases.steps.any_all.closure0 (arg1 : UInt8) (a : UInt8) : Bool := Id.run do
  let t5 := arg1
  return decide (a = t5)

def cases.steps.any_all.closure1 (arg1 : UInt8) (a : UInt8) : Bool := Id.run do
  let t5 := arg1
  return decide (a ≠ t5)

def cases.steps.any_all.closure2 (arg1 : Unit) (a : UInt8) : Bool :=
  decide (a < 100)

def cases.steps.any_all (n : UInt64) (x : UInt8) (y : UInt8) : Rust.M (Bool × Bool) := do
  let t6 := cases.steps.heads n x
  let found := (← Rust.Steps.lazyAny (pure ∘ (cases.steps.any_all.closure0 y)) t6)
  let t14 := Rust.Steps.lazyFilter (pure ∘ (cases.steps.any_all.closure1 y)) (cases.steps.heads n x)
  return (found, (← Rust.Steps.lazyAll (pure ∘ (cases.steps.any_all.closure2 ())) t14))

def cases.steps.searched.closure0 (arg1 : UInt8) (i : UInt64) : Rust.M UInt8 := do
  let t5 := arg1
  return (← cases.steps.item i t5)

def cases.steps.searched.closure1 (arg1 : (UInt8 × UInt8)) (a : UInt8) : Rust.M (Bool × (UInt8 × UInt8)) := do
  let mut arg1 := arg1
  arg1 := ((← arg1.1 +? 1), arg1.2)
  let t9 := arg1.2
  return (decide (a = t9), arg1)

def cases.steps.searched.closure2 (arg1 : UInt8) (i : UInt64) : Rust.M UInt8 := do
  let t5 := arg1
  return (← cases.steps.item i t5)

def cases.steps.searched.closure3 (arg1 : UInt8) (a : UInt8) : Bool := Id.run do
  let t5 := arg1
  return decide (a = t5)

def cases.steps.searched.closure4 (arg1 : UInt8) (i : UInt64) : Rust.M UInt8 := do
  let t5 := arg1
  return (← cases.steps.item i t5)

def cases.steps.searched.closure5 (arg1 : UInt8) (a : UInt8) : Bool := Id.run do
  let t5 := arg1
  return decide (a > t5)

def cases.steps.searched.closure6 (arg1 : UInt8) (i : UInt32) : Rust.M (Option UInt32) := do
  unless ¬((7 : UInt32) = (0 : UInt32)) do throw "attempt to calculate the remainder with a divisor of zero"
  let t14 := arg1
  let t8 := t14.toUInt32
  unless ¬((7 : UInt32) = (0 : UInt32)) do throw "attempt to calculate the remainder with a divisor of zero"
  if (i % 7) = (t8 % 7) then
    unless ¬((7 : UInt32) = (0 : UInt32)) do throw "attempt to divide by zero"
    return (some (i / 7) : (Option UInt32))
  else
    return (none : (Option UInt32))

def cases.steps.searched (n : UInt64) (x : UInt8) (y : UInt8) : Rust.M ((Bool × UInt8) × (Option UInt64) × (Option UInt8) × (Option UInt32)) := do
  let mut seen : UInt8 := 0
  let t7 := Rust.Steps.lazyMap (cases.steps.searched.closure0 x) (Rust.Steps.ofRange ((0 : UInt64), n))
  let r ← Rust.Steps.lazyAnyState (cases.steps.searched.closure1) (seen, y) t7
  seen := r.2.1
  let found := r.1
  let t20 := Rust.Steps.lazyMap (cases.steps.searched.closure2 x) (Rust.Steps.ofRange ((0 : UInt64), n))
  let t29 := Rust.Steps.lazyMap (cases.steps.searched.closure4 x) (Rust.Steps.ofRange ((0 : UInt64), n))
  let t18 := (← Rust.Steps.lazyPosition (pure ∘ (cases.steps.searched.closure3 y)) t20)
  let t38 := Rust.Steps.lazyRev (Rust.Steps.ofRange ((0 : UInt32), n.toUInt32))
  let t27 := (← Rust.Steps.lazyFind (pure ∘ (cases.steps.searched.closure5 y)) t29)
  return ((found, seen), t18, t27, (← Rust.Steps.lazyFindMap (cases.steps.searched.closure6 y) t38))

def cases.steps.backwards.closure0 (arg1 : UInt8) (i : UInt64) : Rust.M (Option UInt8) := do
  unless ¬((2 : UInt64) = (0 : UInt64)) do throw "attempt to calculate the remainder with a divisor of zero"
  if (i % 2) = 0 then
    let t10 := arg1
    return (some (← cases.steps.item i t10) : (Option UInt8))
  else
    return (none : (Option UInt8))

def cases.steps.backwards_loop (n : UInt64) (x : UInt8) (last : (Array UInt8)) (iter : (Rust.Steps UInt8)) : Rust.M ((Array UInt8) × (Array UInt8)) := do
  let mut last := last
  let mut iter := iter
  let r ← Rust.Steps.listNextM iter
  iter := r.1
  let t13 := r.2
  match id t13 with
  | none =>
    let mut evens := Rust.Steps.lazyFilterMap (cases.steps.backwards.closure0 x) (Rust.Steps.lazyRev (Rust.Steps.ofRangeInclusive ((0 : UInt64), n, false)))
    return ((last, (← Rust.Steps.run evens).toArray))
  | some a =>
    last := last.push a
    if (UInt64.ofNat last.size) = 2 then
      let mut evens := Rust.Steps.lazyFilterMap (cases.steps.backwards.closure0 x) (Rust.Steps.lazyRev (Rust.Steps.ofRangeInclusive ((0 : UInt64), n, false)))
      return ((last, (← Rust.Steps.run evens).toArray))
    else
      return (← cases.steps.backwards_loop n x last iter)
partial_fixpoint

def cases.steps.backwards (n : UInt64) (x : UInt8) : Rust.M ((Array UInt8) × (Array UInt8)) := do
  let last := (#[] : (Array UInt8))
  let iter := Rust.Steps.lazyRev (cases.steps.heads n x)
  let r1 ← cases.steps.backwards_loop n x last iter
  return r1

def cases.steps.gathered.closure0 (arg1 : UInt8) (i : UInt64) : Rust.M UInt8 := do
  let t5 := arg1
  return (← cases.steps.item i t5)

def cases.steps.gathered.closure1 (arg1 : UInt8) (a : UInt8) : Bool := Id.run do
  let t5 := arg1
  return decide (a ≠ t5)

def cases.steps.gathered.closure2 (arg1 : UInt8) (i : UInt64) : Rust.M (Vector UInt8 2) := do
  let t8 := arg1
  return #v[(← cases.steps.item i t8), i.toUInt8]

def cases.steps.gathered.closure3 (arg1 : Unit) (a : UInt8) : Bool :=
  decide (a ≠ 1)

def cases.steps.gathered.closure4 (arg1 : UInt8) (i : UInt64) : Rust.M (Option UInt8) := do
  unless ¬((2 : UInt64) = (0 : UInt64)) do throw "attempt to calculate the remainder with a divisor of zero"
  if (i % 2) = 0 then
    let t10 := arg1
    return (some (← cases.steps.item i t10) : (Option UInt8))
  else
    return (none : (Option UInt8))

def cases.steps.gathered (n : UInt64) (x : UInt8) (w : (Array UInt8)) : Rust.M ((Array UInt8) × (Array UInt8) × (Array UInt8)) := do
  let chained := Rust.Steps.append (Rust.Steps.prepend (Rust.lazy (w.toList)) (Rust.Steps.lazyMap (cases.steps.gathered.closure0 x) (Rust.Steps.ofRange ((0 : UInt64), n)))) (Rust.lazy (w.toList))
  let chained1 := Rust.Steps.lazyFilter (pure ∘ (cases.steps.gathered.closure1 x)) chained
  let runs := Rust.Steps.lazyFilter (pure ∘ (cases.steps.gathered.closure3 ())) (Rust.Steps.lazyFlatMap (cases.steps.gathered.closure2 x) Vector.toList (Rust.Steps.ofRange ((0 : UInt64), n)))
  let flat := Rust.Steps.lazyFlatMap pure Option.toList (Rust.Steps.lazyMap (cases.steps.gathered.closure4 x) (Rust.Steps.ofRange ((0 : UInt64), n)))
  let t34 := (← Rust.Steps.run chained1).toArray
  let t36 := (← Rust.Steps.run runs).toArray
  return (t34, t36, (← Rust.Steps.run flat).toArray)

def cases.steps.kept (n : UInt64) (x : UInt8) : Rust.M (Rust.BTreeSet UInt8) := do
  let mut s := (Rust.BTreeSet.empty : (Rust.BTreeSet UInt8))
  s := (← Rust.Steps.lazyFold (fun s k => pure (s.insert k).1) s (cases.steps.heads n x))
  return s

def cases.steps.read.closure0 (arg1 : UInt8) (i : UInt64) : Rust.M UInt8 := do
  let t5 := arg1
  return (← cases.steps.item i t5)

def cases.steps.read.closure1 (arg1 : UInt8) (i : UInt64) : Rust.M UInt8 := do
  let t5 := arg1
  return (← cases.steps.item i t5)

def cases.steps.read.closure2 (arg1 : UInt8) (i : UInt64) : Rust.M UInt8 := do
  let t5 := arg1
  return (← cases.steps.item i t5)

def cases.steps.read.closure3 (arg1 : UInt8) (i : UInt64) : Rust.M UInt8 := do
  let t5 := arg1
  return (← cases.steps.item i t5)

def cases.steps.read.closure4 (arg1 : Unit) (a : UInt8) : UInt8 :=
  a ^^^ 3

def cases.steps.read.closure5 (arg1 : UInt8) (i : UInt64) : Rust.M UInt8 := do
  let t5 := arg1
  return (← cases.steps.item i t5)

def cases.steps.read (n : UInt64) (x : UInt8) : Rust.M (((Option UInt8) × (Option UInt8)) × UInt64 × (Option UInt8) × (Option UInt8) × UInt8) := do
  let mut it := Rust.Steps.lazyMap (cases.steps.read.closure0 x) (Rust.Steps.ofRange ((0 : UInt64), n))
  let r ← Rust.Steps.lazyPeek it
  it := r.1
  let t11 := r.2
  let r1 ← Rust.Steps.listNextM it
  it := r1.1
  let t13 := r1.2
  let peeked := (t11, t13)
  let t16 := (← Rust.Steps.lazyFold (fun n _ => pure (n + 1)) (0 : UInt64) (Rust.Steps.lazyMap (cases.steps.read.closure1 x) (Rust.Steps.ofRange ((0 : UInt64), n))))
  let t22 := (← Rust.Steps.lazyMinByKey pure (Rust.Steps.lazyMap (cases.steps.read.closure2 x) (Rust.Steps.ofRange ((0 : UInt64), n))))
  let t28 := (← Rust.Steps.lazyMinByKey (pure ∘ (cases.steps.read.closure4 ())) (Rust.Steps.lazyMap (cases.steps.read.closure3 x) (Rust.Steps.ofRange ((0 : UInt64), n))))
  return (peeked, t16, t22, t28, (← Rust.Steps.lazyFold (· +? ·) (Rust.Scalar.ofInt 0) (Rust.Steps.lazyMap (cases.steps.read.closure5 x) (Rust.Steps.ofRange ((0 : UInt64), n)))))

def cases.scans.running.closure0 (arg1 : Unit) (t : UInt8) (b : UInt8) : ((Option UInt8) × UInt8) := Id.run do
  let mut t := t
  t := t ^^^ b
  return ((some t : (Option UInt8)), t)

def cases.scans.running (v : (Array UInt8)) : (Rust.Iter ((List UInt8) × UInt8) UInt8) :=
  Rust.Iter.scan (0 : UInt8) (fun s x => pure ((cases.scans.running.closure0 ()) s x)) (Rust.Iter.ofList (v.toList))

def cases.scans.scan_counted (v : (Array UInt8)) : Rust.M UInt64 := do
  return (← Rust.Iter.fold (fun n _ => pure (n + 1)) (0 : UInt64) (cases.scans.running v))

def cases.scans.scan_looped_loop (last : UInt8) (iter : (Rust.Iter ((List UInt8) × UInt8) UInt8)) : Rust.M UInt8 := do
  let mut last := last
  let mut iter := iter
  let r ← Rust.Iter.nextItem iter
  iter := r.1
  let t10 := r.2
  match id t10 with
  | none =>
    return (last)
  | some t =>
    last := t
    return (← cases.scans.scan_looped_loop last iter)
partial_fixpoint

def cases.scans.scan_looped (v : (Array UInt8)) : Rust.M UInt8 := do
  let last : UInt8 := 0
  let iter := cases.scans.running v
  let r1 ← cases.scans.scan_looped_loop last iter
  return r1

def cases.scans.Split.Iterator.next (self : cases.scans.Split) : Rust.M ((Option String) × cases.scans.Split) := do
  let mut self := self
  let t3 := Rust.branch self.rest
  match t3 with
  | .Continue val =>
    let s := val
    let t10 := Rust.strFind s '/'
    match t10 with
    | none =>
      self := { self with rest := (none : (Option String)) }
      return ((some s : (Option String)), self)
    | some i =>
      let t17 := (← Rust.strSliceFrom s (← i +? 1))
      let t16 := t17
      self := { self with rest := (some t16 : (Option String)) }
      let t25 := (← Rust.strSliceTo s i)
      let t24 := t25
      return ((some t24 : (Option String)), self)
  | .Break t3_01 =>
    return ((none : (Option String)), self)

def cases.scans.heads.closure0 (arg1 : Unit) («end» : UInt64) (part : String) : Rust.M ((Option UInt64) × UInt64) := do
  let mut «end» := «end»
  let t5 := Rust.strLen part
  let t7 := if decide («end» > 0) then (1 : UInt64) else 0
  let t4 := (← t5 +? t7)
  «end» := (← «end» +? t4)
  return ((some «end» : (Option UInt64)), «end»)

def cases.scans.heads.closure1 (arg1 : String) («end» : UInt64) : Rust.M String := do
  let t7 := arg1
  let t3 := (← Rust.strSliceTo t7 «end»)
  return t3

def cases.scans.heads (s : String) : (Rust.Iter (Option (List UInt64) × (cases.scans.Split × UInt64)) String) := Id.run do
  let ends := Rust.Iter.scan (0 : UInt64) (cases.scans.heads.closure0 ()) (Rust.Iter.mk ({ rest := if !(s.isEmpty) then some s else none } : cases.scans.Split) (cases.scans.Split.Iterator.next))
  return Rust.Iter.map (cases.scans.heads.closure1 s) (Rust.Iter.chain (Rust.Iter.ofList [(0 : UInt64)]) ends)

def cases.scans.within.closure0 (arg1 : UInt64) (h : String) : Bool := Id.run do
  let t6 := arg1
  return decide ((Rust.strLen h) = t6)

def cases.scans.within (s : String) (n : UInt64) : Rust.M Bool := do
  let t4 := cases.scans.heads s
  return (← Rust.Iter.any (pure ∘ (cases.scans.within.closure0 n)) t4)

def cases.scans.plus.closure0 (arg1 : UInt8) (n : UInt8) (b : UInt8) : Rust.M ((Option UInt8) × UInt8) := do
  let mut n := n
  n := (← n +? 1)
  if n > 20 then
    return ((none : (Option UInt8)), n)
  else
    let t9 := arg1
    return ((some (← b +? t9) : (Option UInt8)), n)

def cases.scans.plus (left : UInt16) (step : UInt8) (x : UInt8) : (Rust.Iter (cases.adaptors.Fall × UInt8) UInt8) :=
  Rust.Iter.scan (0 : UInt8) (cases.scans.plus.closure0 x) (Rust.Iter.mk ({ left := left, step := step } : cases.adaptors.Fall) (cases.adaptors.Fall.Iterator.next))

def cases.scans.fallen.closure0 (arg1 : UInt8) (b : UInt8) : Bool := Id.run do
  let t5 := arg1
  return decide (b = t5)

def cases.scans.fallen.closure1 (arg1 : Unit) (b : UInt8) : Rust.M UInt8 := do
  return (← b *? 2)

def cases.scans.fallen.closure2 (arg1 : UInt8) (b : UInt8) : Bool := Id.run do
  let t5 := arg1
  return decide (b = t5)

def cases.scans.fallen.closure3 (arg1 : UInt8) (b : UInt8) : Bool := Id.run do
  let t5 := arg1
  return decide (b = t5)

def cases.scans.fallen (left : UInt16) (step : UInt8) (x : UInt8) (y : UInt8) : Rust.M (Bool × Bool × Bool) := do
  let t7 := cases.scans.plus left step x
  let t15 := Rust.Iter.map (cases.scans.fallen.closure1 ()) (Rust.Iter.chain (Rust.Iter.ofList [y]) (cases.scans.plus left step x))
  let t5 := (← Rust.Iter.any (pure ∘ (cases.scans.fallen.closure0 y)) t7)
  let t28 := Rust.Iter.chain (cases.scans.plus left step x) (Rust.Iter.ofList [y])
  let t13 := (← Rust.Iter.any (pure ∘ (cases.scans.fallen.closure2 x)) t15)
  return (t5, t13, (← Rust.Iter.any (pure ∘ (cases.scans.fallen.closure3 y)) t28))

def cases.scans.totals.closure0 (arg1 : UInt8) (arg2 : UInt8) : Rust.M UInt8 := do
  let b := arg2
  let t7 := arg1
  let t5 := t7
  unless ¬(t5 = 0) do throw "attempt to divide by zero"
  return b / t5

def cases.scans.totals.closure1 (arg1 : Unit) (t : UInt8) (b : UInt8) : Rust.M ((Option UInt8) × UInt8) := do
  let mut t := t
  t := (← t +? b)
  return ((some t : (Option UInt8)), t)

def cases.scans.totals.closure2 (arg1 : Unit) (t : UInt64) (i : UInt64) : Rust.M ((Option UInt64) × UInt64) := do
  let mut t := t
  t := (← t +? i)
  return (if decide (t ≤ 1000) then some t else none, t)

def cases.scans.totals.closure3 (arg1 : UInt8) (t : UInt8) : Bool := Id.run do
  let t5 := arg1
  return decide (t = t5)

def cases.scans.totals.closure4 (arg1 : UInt64) (t : UInt64) : Bool := Id.run do
  let t5 := arg1
  return decide (t = t5)

def cases.scans.totals (v : (Array UInt8)) (d : UInt8) (n : UInt64) (y : UInt64) : Rust.M (Bool × Bool) := do
  let shares := Rust.Iter.scan (0 : UInt8) (cases.scans.totals.closure1 ()) (Rust.Iter.ofLazy (Rust.lazyMap (cases.scans.totals.closure0 d) (Rust.lazy (v.toList))))
  let sums := Rust.Iter.scan (0 : UInt64) (cases.scans.totals.closure2 ()) (Rust.Iter.ofSteps (Rust.Steps.ofRange ((0 : UInt64), n)))
  let t16 := (← Rust.Iter.any (pure ∘ (cases.scans.totals.closure3 d)) shares)
  return (t16, (← Rust.Iter.any (pure ∘ (cases.scans.totals.closure4 y)) sums))

def cases.scans.first_before.closure0 (arg1 : UInt64) (i : UInt64) : Rust.M Bool := do
  let t7 := arg1
  let t4 := t7
  let t5 := i
  return decide ((← t4 -? t5) = 1)

def cases.scans.first_before.closure1 (arg1 : Unit) (t : UInt64) (i : UInt64) : Rust.M ((Option UInt64) × UInt64) := do
  let mut t := t
  t := (← t +? i)
  return ((some t : (Option UInt64)), t)

def cases.scans.first_before.closure2 (arg1 : UInt64) (x : UInt64) : Bool := Id.run do
  let t5 := arg1
  return decide (x = t5)

def cases.scans.first_before (n : UInt64) (y : UInt64) : Rust.M Bool := do
  let t4 := Rust.Iter.chain (Rust.Iter.ofList [y]) (Rust.Iter.scan (0 : UInt64) (cases.scans.first_before.closure1 ()) (Rust.Iter.ofSteps (Rust.Steps.lazyFilter (cases.scans.first_before.closure0 n) (Rust.Steps.ofRange ((0 : UInt64), n)))))
  return (← Rust.Iter.any (pure ∘ (cases.scans.first_before.closure2 y)) t4)

def cases.scans.stepper.closure0 (arg1 : UInt8) (t : UInt8) (b : UInt8) : Rust.M ((Option UInt8) × UInt8) := do
  let mut t := t
  let t5 := b
  let t6 := arg1
  unless ¬(t6 = 0) do throw "attempt to divide by zero"
  let t4 := t5 / t6
  t := (← t +? t4)
  return ((some t : (Option UInt8)), t)

def cases.scans.stepper (d : UInt8) : Rust.M UInt8 := do
  unless ¬(d = 0) do throw "attempt to divide by zero"
  let k := 100 / d
  return k

def cases.scans.stepped.closure0 (arg1 : UInt8) (t : UInt8) : Bool := Id.run do
  let t5 := arg1
  return decide (t = t5)

def cases.scans.stepped (v : (Array UInt8)) (d : UInt8) (y : UInt8) : Rust.M Bool := do
  let arg := (← cases.scans.stepper d)
  let t5 := Rust.Iter.scan (0 : UInt8) (cases.scans.stepper.closure0 arg) (Rust.Iter.ofList (v.toList))
  return (← Rust.Iter.any (pure ∘ (cases.scans.stepped.closure0 y)) t5)

def cases.scans.picked.closure0 (arg1 : Unit) (t : UInt8) (b : UInt8) : Rust.M ((Option UInt8) × UInt8) := do
  let mut t := t
  let t4 := b
  t := (← t +? t4)
  return ((some t : (Option UInt8)), t)

def cases.scans.picked.closure1 (arg1 : UInt8) (t : UInt8) : Bool := Id.run do
  let t5 := arg1
  return decide (t = t5)

def cases.scans.picked (v : (Array UInt8)) (w : (Array UInt8)) (up : Bool) (y : UInt8) : Rust.M Bool := do
  let f := ()
  let mut it : (Rust.Iter ((List UInt8) × UInt8) UInt8) := default
  if up then
    it := Rust.Iter.scan (0 : UInt8) (cases.scans.picked.closure0 f) (Rust.Iter.ofList (v.toList))
  else
    it := Rust.Iter.scan (1 : UInt8) (cases.scans.picked.closure0 f) (Rust.Iter.ofList (w.toList))
  return (← Rust.Iter.any (pure ∘ (cases.scans.picked.closure1 y)) it)

def cases.roots.ranged.closure0 (arg1 : Unit) (arg2 : (UInt8 × UInt8)) : UInt8 := Id.run do
  let k := arg2.1
  return k

def cases.roots.ranged (m : (Rust.BTreeMap UInt8 UInt8)) (s : (Rust.BTreeSet UInt8)) (a : UInt8) (b : UInt8) : Rust.M ((Array UInt8) × (Array UInt8)) := do
  let t5 := ((← Rust.BTreeMap.range m (Rust.Bound.rangeInclusive (a, b, false))).map (cases.roots.ranged.closure0 ())).toArray
  return (t5, (← Rust.BTreeSet.range s (Rust.Bound.range (a, b))).toArray)

def cases.roots.new_map (a : UInt8) (b : UInt8) : Rust.M UInt64 := do
  return (← Rust.BTreeMap.range (Rust.BTreeMap.empty : (Rust.BTreeMap UInt8 UInt8)) (Rust.Bound.rangeInclusive (a, b, false))).length.toUInt64

def cases.roots.default_map (a : UInt8) (b : UInt8) : Rust.M UInt64 := do
  let r := ({ m := (Rust.BTreeMap.empty : (Rust.BTreeMap UInt8 UInt8)) } : cases.roots.Rooted)
  return (← Rust.BTreeMap.range r.m (Rust.Bound.rangeInclusive (a, b, false))).length.toUInt64

def cases.roots.taken (m : (Rust.BTreeMap UInt8 UInt8)) (a : UInt8) (b : UInt8) : Rust.M (UInt64 × UInt64) := do
  let mut m := m
  let t := m
  m := (Rust.BTreeMap.empty : (Rust.BTreeMap UInt8 UInt8))
  let t7 := (← Rust.BTreeMap.range m (Rust.Bound.rangeInclusive (a, b, false))).length.toUInt64
  return (t7, (← Rust.BTreeMap.range t (Rust.Bound.rangeInclusive (a, b, false))).length.toUInt64)

def cases.roots.removed (m : (Rust.BTreeMap UInt8 UInt8)) (k : UInt8) (a : UInt8) (b : UInt8) : Rust.M UInt64 := do
  let mut m := m
  let r := Rust.BTreeMap.insert m k (1 : UInt8)
  m := r.1
  let t11 := k
  let r1 := Rust.BTreeMap.remove m t11
  m := r1.1
  return (← Rust.BTreeMap.range m (Rust.Bound.rangeInclusive (a, b, false))).length.toUInt64

def cases.roots.popped (m : (Rust.BTreeMap UInt8 UInt8)) (k : UInt8) (a : UInt8) (b : UInt8) : Rust.M UInt64 := do
  let mut m := m
  let r := Rust.BTreeMap.insert m k (1 : UInt8)
  m := r.1
  let r1 := Rust.BTreeMap.popFirst m
  m := r1.1
  return (← Rust.BTreeMap.range m (Rust.Bound.rangeInclusive (a, b, false))).length.toUInt64

def cases.roots.retained.closure0 (arg1 : Unit) (arg2 : UInt8) (v : UInt8) : (Bool × UInt8) :=
  (decide (v > 1), v)

def cases.roots.retained (m : (Rust.BTreeMap UInt8 UInt8)) (k : UInt8) (a : UInt8) (b : UInt8) : Rust.M UInt64 := do
  let mut m := m
  let r := Rust.BTreeMap.insert m k (1 : UInt8)
  m := r.1
  m := Rust.BTreeMap.retain m (cases.roots.retained.closure0 ())
  return (← Rust.BTreeMap.range m (Rust.Bound.rangeInclusive (a, b, false))).length.toUInt64

def cases.roots.cloned (m : (Rust.BTreeMap UInt8 UInt8)) (k : UInt8) (a : UInt8) (b : UInt8) : Rust.M UInt64 := do
  let mut m := m
  let r := Rust.BTreeMap.insert m k (1 : UInt8)
  m := r.1
  let t11 := k
  let r1 := Rust.BTreeMap.remove m t11
  m := r1.1
  return (← Rust.BTreeMap.range (Rust.BTreeMap.clone m) (Rust.Bound.rangeInclusive (a, b, false))).length.toUInt64

def cases.roots.entered (m : (Rust.BTreeMap UInt8 UInt8)) (k : UInt8) (a : UInt8) (b : UInt8) : Rust.M (Bool × UInt64) := do
  let mut vacant : Bool := default
  match m.get k with
  | none =>
    vacant := true
  | some _ =>
    vacant := false
  return (vacant, (← Rust.BTreeMap.range m (Rust.Bound.rangeInclusive (a, b, false))).length.toUInt64)

def cases.roots.or_inserted (m : (Rust.BTreeMap UInt8 UInt8)) (k : UInt8) (a : UInt8) (b : UInt8) : Rust.M UInt64 := do
  let mut m := m
  m := m.orInsertWith k (fun _ => (0 : UInt8))
  m := m.setAt k (← (m.valueAt k) +? 1)
  let t13 := k
  let r := Rust.BTreeMap.remove m t13
  m := r.1
  return (← Rust.BTreeMap.range m (Rust.Bound.rangeInclusive (a, b, false))).length.toUInt64

def cases.roots.compared (k : UInt8) : ((Bool × Ordering) × (Bool × Ordering)) := Id.run do
  let mut e := (Rust.BTreeMap.empty : (Rust.BTreeMap UInt8 UInt8))
  let r := Rust.BTreeMap.insert e k (1 : UInt8)
  e := r.1
  let t9 := k
  let r1 := Rust.BTreeMap.remove e t9
  e := r1.1
  let f := (Rust.BTreeMap.empty : (Rust.BTreeMap UInt8 UInt8))
  let t13 := (({ m := Rust.BTreeMap.clone e } : cases.roots.Rooted), ({ m := Rust.BTreeMap.clone f } : cases.roots.Rooted))
  let re := t13.1
  let rf := t13.2
  let t27 := f
  let t35 := rf
  return ((e == f, compare e t27), (re == rf, compare re t35))

def cases.roots.new_set (a : UInt8) (b : UInt8) : Rust.M UInt64 := do
  return (← Rust.BTreeSet.range (Rust.BTreeSet.empty : (Rust.BTreeSet UInt8)) (Rust.Bound.rangeInclusive (a, b, false))).length.toUInt64

def cases.roots.from_none (a : UInt8) (b : UInt8) : Rust.M UInt64 := do
  return (← Rust.BTreeSet.range (Rust.BTreeSet.ofList #v[].toList) (Rust.Bound.rangeInclusive (a, b, false))).length.toUInt64

def cases.roots.collected.closure0 (arg1 : Unit) (x : UInt8) : Bool :=
  decide (x > 200)

def cases.roots.collected (v : (Array UInt8)) (a : UInt8) (b : UInt8) : Rust.M UInt64 := do
  let s := Rust.BTreeSet.ofList ((v.toList).filter (cases.roots.collected.closure0 ()))
  return (← Rust.BTreeSet.range s (Rust.Bound.rangeInclusive (a, b, false))).length.toUInt64

def cases.roots.extended.closure0 (arg1 : Unit) (x : UInt8) : Bool :=
  decide (x > 200)

def cases.roots.extended (v : (Array UInt8)) (a : UInt8) (b : UInt8) : Rust.M UInt64 := do
  let mut s := (Rust.BTreeSet.empty : (Rust.BTreeSet UInt8))
  s := s.extend ((v.toList).filter (cases.roots.extended.closure0 ()))
  return (← Rust.BTreeSet.range s (Rust.Bound.rangeInclusive (a, b, false))).length.toUInt64

def cases.roots.set_removed (s : (Rust.BTreeSet UInt8)) (k : UInt8) (a : UInt8) (b : UInt8) : Rust.M UInt64 := do
  let mut s := s
  let r := Rust.BTreeSet.insert s k
  s := r.1
  let t11 := k
  let r1 := Rust.BTreeSet.remove s t11
  s := r1.1
  return (← Rust.BTreeSet.range s (Rust.Bound.rangeInclusive (a, b, false))).length.toUInt64

def cases.roots.set_popped (s : (Rust.BTreeSet UInt8)) (k : UInt8) (a : UInt8) (b : UInt8) : Rust.M UInt64 := do
  let mut s := s
  let r := Rust.BTreeSet.insert s k
  s := r.1
  let r1 := Rust.BTreeSet.popFirst s
  s := r1.1
  return (← Rust.BTreeSet.range s (Rust.Bound.rangeInclusive (a, b, false))).length.toUInt64

def cases.roots.set_cloned (s : (Rust.BTreeSet UInt8)) (k : UInt8) (a : UInt8) (b : UInt8) : Rust.M UInt64 := do
  let mut s := s
  let r := Rust.BTreeSet.insert s k
  s := r.1
  let t11 := k
  let r1 := Rust.BTreeSet.remove s t11
  s := r1.1
  return (← Rust.BTreeSet.range (Rust.BTreeSet.clone s) (Rust.Bound.rangeInclusive (a, b, false))).length.toUInt64

def cases.roots.nested_cloned (s : (Rust.BTreeSet UInt8)) (k : UInt8) (a : UInt8) (b : UInt8) : Rust.M UInt64 := do
  let mut s := s
  let r := Rust.BTreeSet.insert s k
  s := r.1
  let t11 := k
  let r1 := Rust.BTreeSet.remove s t11
  s := r1.1
  let mut m := (Rust.BTreeMap.empty : (Rust.BTreeMap UInt8 (Rust.BTreeSet UInt8)))
  let r2 := Rust.BTreeMap.insert m k s
  m := r2.1
  let t24 := k
  let t19 := (← Rust.BTreeMap.index (← (Rust.BTreeMap.cloneValues (pure ∘ Rust.BTreeSet.clone)) m) t24)
  return (← Rust.BTreeSet.range t19 (Rust.Bound.rangeInclusive (a, b, false))).length.toUInt64

def cases.roots.range_by (m : (Rust.BTreeMap UInt8 UInt8)) (r : (UInt8 × UInt8 × Bool)) : Rust.M UInt64 := do
  return (← Rust.BTreeMap.range m (Rust.Bound.rangeInclusive r)).length.toUInt64

def cases.roots.last_kept (k : UInt8) (a : UInt8) (b : UInt8) : Rust.M UInt64 := do
  let mut e := (Rust.BTreeMap.empty : (Rust.BTreeMap UInt8 UInt8))
  let r := Rust.BTreeMap.insert e k (1 : UInt8)
  e := r.1
  let t11 := k
  let r1 := Rust.BTreeMap.remove e t11
  e := r1.1
  let s := Rust.BTreeSet.ofList #v[(Rust.BTreeMap.empty : (Rust.BTreeMap UInt8 UInt8)), e].toList
  let t16 := (s.items.head?).elim (0 : UInt64) Rust.BTreeMap.len
  let t26 := "one item"
  let t22 := (← Rust.expect (s.items.head?) t26)
  let t19 := (← Rust.BTreeMap.range t22 (Rust.Bound.rangeInclusive (a, b, false))).length.toUInt64
  return (← t16 +? t19)

def cases.roots.projected (k : UInt8) : UInt64 := Id.run do
  let mut p := ({ m := (Rust.BTreeMap.empty : (Rust.BTreeMap UInt8 UInt8)) } : cases.roots.Projected)
  let r := Rust.BTreeMap.insert p.m k (1 : UInt8)
  p := { p with m := r.1 }
  return p.m.len

def cases.roots.cloned_refs.closure0 (arg1 : Unit) (m : (Rust.BTreeMap UInt8 UInt8)) : Bool := Id.run do
  let t4 := m
  return t4.entries.isEmpty

def cases.roots.cloned_refs (ms : (Array (Rust.BTreeMap UInt8 UInt8))) : UInt64 :=
  ((ms.toList).filter (cases.roots.cloned_refs.closure0 ())).length.toUInt64

def cases.roots.set_compared (k : UInt8) : (Bool × (Bool × Bool)) := Id.run do
  let mut e := (Rust.BTreeSet.empty : (Rust.BTreeSet UInt8))
  let r1 := Rust.BTreeSet.insert e k
  e := r1.1
  let t9 := k
  let r2 := Rust.BTreeSet.remove e t9
  e := r2.1
  let t12 := ((Rust.VecDeque.empty : (Rust.VecDeque (Rust.BTreeSet UInt8))), (Rust.VecDeque.empty : (Rust.VecDeque (Rust.BTreeSet UInt8))))
  let mut q := t12.1
  let mut r := t12.2
  q := q.pushBack (Rust.BTreeSet.clone e)
  r := r.pushBack (Rust.BTreeSet.empty : (Rust.BTreeSet UInt8))
  let o := (some (Rust.BTreeSet.clone e) : (Option (Rust.BTreeSet UInt8))) == (some (Rust.BTreeSet.empty : (Rust.BTreeSet UInt8)) : (Option (Rust.BTreeSet UInt8)))
  return (o, (q == r, ({ x0 := e } : (Rust.Reverse (Rust.BTreeSet UInt8))) == ({ x0 := (Rust.BTreeSet.empty : (Rust.BTreeSet UInt8)) } : (Rust.Reverse (Rust.BTreeSet UInt8)))))

def cases.formats.Count.Display.fmt (self : cases.formats.Count) (f : String) : Rust.M ((Except Unit Unit) × String) := do
  let mut f := f
  let args := (self.x0)
  let t25 := args
  let args1 := #v[(Rust.Fmt.str (toString t25.toNat))]
  let t16 := args1
  let r ← (Rust.Fmt.new [.lit "#", .arg] t16.toList) f
  let t5 := r.1
  f := r.2
  let t4 := Rust.branchExcept t5
  match t4 with
  | .Continue t4_0 =>
    let t24 := "/"
    let r1 ← (Rust.Fmt.str t24) f
    let ret := r1.1
    f := r1.2
    return (ret, f)
  | .Break residual =>
    return ((Rust.fromResidualExcept residual : (Except Unit Unit)), f)

def cases.formats.Picky.Display.fmt (self : cases.formats.Picky) (f : String) : Rust.M ((Except Unit Unit) × String) := do
  let mut f := f
  if self.x0 > 200 then
    return ((Except.error () : (Except Unit Unit)), f)
  else
    let t13 := self.x0
    let args := ((← t13 +? 100))
    let t22 := args
    let args1 := #v[(Rust.Fmt.str (toString t22.toNat))]
    let t21 := args1
    let r ← (Rust.Fmt.new [.arg] t21.toList) f
    let ret := r.1
    f := r.2
    return (ret, f)

def cases.formats.Wrap.Display.fmt (self : cases.formats.Wrap) (f : String) : Rust.M ((Except Unit Unit) × String) := do
  let mut f := f
  let args := (self.x0)
  let t14 := args
  let args1 := #v[(cases.formats.Picky.Display.fmt t14)]
  let t13 := args1
  let r ← (Rust.Fmt.new [.lit "<", .arg, .lit ">"] t13.toList) f
  let ret := r.1
  f := r.2
  return (ret, f)

def cases.formats.shown (s : String) (c : Char) (b : Bool) (x : UInt8) (y : Int64) (z : Rust.Int128) (w : Rust.UInt128) : Rust.M String := do
  let args := (s)
  let t54 := args
  let args1 := #v[(Rust.Fmt.str t54)]
  let t19 := args1
  let t := (← Rust.format (Rust.Fmt.new [.arg] t19.toList))
  let args2 := (({ x0 := x } : cases.formats.Count), t, c, b, x, y, z, w)
  let t55 := args2.2.1
  let t56 := args2.2.2.1
  let t57 := args2.2.2.2.1
  let t58 := args2.2.2.2.2.1
  let t59 := args2.2.2.2.2.2.1
  let t60 := args2.2.2.2.2.2.2.1
  let t61 := args2.2.2.2.2.2.2.2
  let t62 := args2.1
  let args3 := #v[(Rust.Fmt.str t55), (Rust.Fmt.str (toString t56)), (Rust.Fmt.str (toString t57)), (Rust.Fmt.str (toString t58.toNat)), (Rust.Fmt.str (toString t59.toInt)), (Rust.Fmt.str (toString t60.toInt)), (Rust.Fmt.str (toString t61.toNat)), (cases.formats.Count.Display.fmt t62)]
  let t53 := args3
  return (← Rust.format (Rust.Fmt.new [.lit "[", .arg, .lit "|", .arg, .lit "|", .arg, .lit "|", .arg, .lit "|", .arg, .lit "|", .arg, .lit "|", .arg, .lit "|", .arg, .lit "]"] t53.toList))

def cases.formats.picky (a : UInt8) (b : UInt8) : Rust.M String := do
  let args := (({ x0 := a } : cases.formats.Picky), ({ x0 := ({ x0 := b } : cases.formats.Picky) } : cases.formats.Wrap))
  let t22 := args.1
  let t23 := args.2
  let args1 := #v[(cases.formats.Picky.Display.fmt t22), (cases.formats.Wrap.Display.fmt t23)]
  let t21 := args1
  return (← Rust.format (Rust.Fmt.new [.arg, .lit "-", .arg] t21.toList))

def cases.formats.long (s : String) : Rust.M String := do
  let args := (s)
  let t13 := args
  let args1 := #v[(Rust.Fmt.str t13)]
  let t12 := args1
  return (← Rust.format (Rust.Fmt.new [.arg, .lit "0123456789012345678901234567890123456789012345678901234567890123456789012345678901234567890123456789012345678901234567890123456789"] t12.toList))

def cases.formats.plain : Rust.M (String × String) := do
  let t1 := (← Rust.format (Rust.Fmt.str "plain"))
  return (t1, (← Rust.format (Rust.Fmt.str "5-x")))

def cases.formats.Span.RangeBounds.start_bound (self : cases.formats.Span) : (Rust.Bound String) := Id.run do
  if self.«open» then
    let t6 := self.lo
    let t4 := t6
    return (Rust.Bound.excluded t4 : (Rust.Bound String))
  else
    let t10 := self.lo
    let t8 := t10
    return (Rust.Bound.included t8 : (Rust.Bound String))

def cases.formats.Span.RangeBounds.end_bound (self : cases.formats.Span) : (Rust.Bound String) :=
  self.hi.elim (Rust.Bound.unbounded : (Rust.Bound String)) Rust.Bound.excluded

def cases.formats.spanned.closure0 (arg1 : Unit) (arg2 : (String × UInt8)) : UInt8 := Id.run do
  let v := arg2.2
  return v

def cases.formats.spanned (m : (Rust.BTreeMap String UInt8)) (s : (Rust.BTreeSet String)) (lo : String) (hi : (Option String)) («open» : Bool) : Rust.M ((Array UInt8) × UInt64) := do
  let span := ({ lo := lo, hi := hi, «open» := «open» } : cases.formats.Span)
  let t10 := ((← Rust.BTreeMap.range m (cases.formats.Span.RangeBounds.start_bound span, cases.formats.Span.RangeBounds.end_bound span)).map (cases.formats.spanned.closure0 ())).toArray
  return (t10, (← Rust.BTreeSet.range s (cases.formats.Span.RangeBounds.start_bound span, cases.formats.Span.RangeBounds.end_bound span)).length.toUInt64)

def cases.formats.checked (x : UInt8) (s : String) : Rust.M UInt8 := do
  if ¬(x ≠ 1) then
    throw "assertion failed: x != 1"
  if true then
    if ¬(x ≠ 2) then
      throw (← Rust.panicMessage (Rust.Fmt.str "two"))
  if x = 3 then
    let args := (x, s)
    let t66 := args.1
    let t67 := args.2
    let args1 := #v[(Rust.Fmt.str (toString t66.toNat)), (Rust.Fmt.str t67)]
    let t33 := args1
    throw (← Rust.panicMessage (Rust.Fmt.new [.lit "three ", .arg, .lit " ", .arg] t33.toList))
  if ¬(x ≠ 4) then
    let t43 := Rust.cast Int64 x
    let args2 := ((← t43 -? 5))
    let t68 := args2
    let args3 := #v[(Rust.Fmt.str (toString t68.toInt))]
    let t52 := args3
    throw (← Rust.panicMessage (Rust.Fmt.new [.lit "four: ", .arg] t52.toList))
  if x = 5 then
    throw "internal error: entered unreachable code"
  if x = 6 then
    let t65 := x
    throw (← Rust.panicMessage (Rust.Fmt.str (toString t65.toNat)))
  return x

def cases.formats.labeled (x : UInt8) : Rust.M String := do
  let args := (({ x0 := x } : cases.formats.Count))
  let t31 := args
  let args1 := #v[(cases.formats.Count.Display.fmt t31)]
  let t15 := args1
  let s := (← Rust.format (Rust.Fmt.new [.arg] t15.toList))
  if ¬(x ≠ 7) then
    let args2 := (x)
    let t32 := args2
    let args3 := #v[(Rust.Fmt.str (toString t32.toNat))]
    let t30 := args3
    throw (← Rust.panicMessage (Rust.Fmt.new [.lit "seven: ", .arg] t30.toList))
  return s

def cases.formats.named (m : (Rust.BTreeMap String UInt8)) (k : String) : ((Option UInt8) × (Option UInt8) × UInt64) := Id.run do
  let mut m := m
  let got := m.get k
  let r := Rust.BTreeMap.remove m k
  m := r.1
  let t8 := r.2
  return (got, t8, m.len)

def cases.formats.bound (kind : UInt8) («at» : UInt8) : (Rust.Bound UInt8) := Id.run do
  if kind = 0 then
    return (Rust.Bound.included «at» : (Rust.Bound UInt8))
  else if kind = 1 then
    return (Rust.Bound.excluded «at» : (Rust.Bound UInt8))
  else
    return (Rust.Bound.unbounded : (Rust.Bound UInt8))

def cases.formats.Window.RangeBounds.start_bound (self : cases.formats.Window) : (Rust.Bound UInt8) := Id.run do
  let t4 := self.lo
  return cases.formats.bound self.kinds.1 t4

def cases.formats.Window.RangeBounds.end_bound (self : cases.formats.Window) : (Rust.Bound UInt8) := Id.run do
  let t4 := self.hi
  return cases.formats.bound self.kinds.2 t4

def cases.formats.«at» (b : (Rust.Bound UInt8)) : (Option UInt8) := Id.run do
  match b with
  | .included b_0 =>
    let mut x := b_0
    return (some x : (Option UInt8))
  | .excluded b_01 =>
    let mut x := b_01
    return (some x : (Option UInt8))
  | .unbounded =>
    return (none : (Option UInt8))

def cases.formats.windowed.closure0 (arg1 : Unit) (arg2 : (UInt8 × UInt8)) : UInt8 := Id.run do
  let k := arg2.1
  return k

def cases.formats.windowed (m : (Rust.BTreeMap UInt8 UInt8)) (w : cases.formats.Window) (k : UInt8) : Rust.M ((Array UInt8) × UInt64 × ((Option UInt8) × (Option UInt8))) := do
  let mut e := (Rust.BTreeSet.empty : (Rust.BTreeSet UInt8))
  let r := Rust.BTreeSet.insert e k
  e := r.1
  let t11 := k
  let r1 := Rust.BTreeSet.remove e t11
  e := r1.1
  let read := (cases.formats.«at» (cases.formats.Window.RangeBounds.start_bound w), cases.formats.«at» (cases.formats.Window.RangeBounds.end_bound w))
  let t19 := ((← Rust.BTreeMap.range m (cases.formats.Window.RangeBounds.start_bound w, cases.formats.Window.RangeBounds.end_bound w)).map (cases.formats.windowed.closure0 ())).toArray
  return (t19, (← Rust.BTreeSet.range e (cases.formats.Window.RangeBounds.start_bound w, cases.formats.Window.RangeBounds.end_bound w)).length.toUInt64, read)

def cases.short.Span.RangeBounds.start_bound (self : cases.short.Span) : (Rust.Bound String) := Id.run do
  let t3 := self.lo
  return (Rust.Bound.included t3 : (Rust.Bound String))

def cases.short.Span.RangeBounds.end_bound (self : cases.short.Span) : (Rust.Bound String) := Id.run do
  let t3 := self.hi
  return (Rust.Bound.excluded t3 : (Rust.Bound String))

def cases.short.made (a : String) (b : String) (how : UInt8) : Rust.M _root_.fixture_dep.short.Short := do
  if how = 0 then
    return (← _root_.fixture_dep.short.Short.new a)
  else if how = 1 then
    return (← _root_.fixture_dep.short.Short.shared (← _root_.fixture_dep.short.Short.new a))
  else
    return (← _root_.fixture_dep.short.Short.join a b)

def cases.short.tagged (x : _root_.fixture_dep.short.Short) : _root_.fixture_dep.short.Tag := Id.run do
  let mut v := (#[] : (Array _root_.fixture_dep.short.Short))
  v := v.push x
  return (_root_.fixture_dep.short.Tag.Of v : _root_.fixture_dep.short.Tag)

def cases.short.compared (x : _root_.fixture_dep.short.Short) (y : _root_.fixture_dep.short.Short) (n : UInt8) : Rust.M ((Ordering × Bool) × (String × (Bool × (Ordering × Bool)))) := do
  let t6 := (({ name := x, n := n } : _root_.fixture_dep.short.Named), ({ name := y, n := n } : _root_.fixture_dep.short.Named))
  let nx := t6.1
  let ny := t6.2
  let t17 := (cases.short.tagged x, cases.short.tagged y)
  let tx := t17.1
  let ty := t17.2
  let args := ((← x.as_str))
  let t62 := args
  let args1 := #v[(Rust.Fmt.str t62)]
  let t35 := args1
  let s := (← Rust.format (Rust.Fmt.new [.arg] t35.toList))
  let t37 := (← _root_.fixture_dep.short.Short.Ord.cmp x y)
  let t53 := ny
  let t36 := (t37, (← _root_.fixture_dep.short.Short.PartialEq.eq x y))
  let t46 := nx == ny
  let t50 := compare nx t53
  let mut t54 : Bool := default
  if compare tx ty = .lt then
    t54 := true
  else
    let t61 := (_root_.fixture_dep.short.Tag.Bare : _root_.fixture_dep.short.Tag)
    t54 := t61 == tx
  return (t36, (s, (t46, (t50, t54))))

def cases.short.picked (x : _root_.fixture_dep.short.Short) (y : _root_.fixture_dep.short.Short) : Rust.M ((Bool × Bool) × (Ordering × (String × String))) := do
  let t6 := if (← _root_.fixture_dep.short.Short.Ord.cmp x y) == .gt then y else x
  let t5 := (t6, if (← _root_.fixture_dep.short.Short.Ord.cmp x y) == .gt then x else y)
  let lo := t5.1
  let hi := t5.2
  let t17 := (← _root_.fixture_dep.short.Short.Ord.cmp x y) == .lt
  let t28 := x
  let t30 := y
  let t16 := (t17, (← _root_.fixture_dep.short.Short.Ord.cmp x y) != .lt)
  let t26 := (← _root_.fixture_dep.short.Short.Ord.cmp t28 t30)
  let args := ((← lo.as_str))
  let t60 := args
  let args1 := #v[(Rust.Fmt.str t60)]
  let t45 := args1
  let t32 := (← Rust.format (Rust.Fmt.new [.arg] t45.toList))
  let args2 := ((← hi.as_str))
  let t61 := args2
  let args3 := #v[(Rust.Fmt.str t61)]
  let t59 := args3
  return (t16, (t26, (t32, (← Rust.format (Rust.Fmt.new [.arg] t59.toList)))))

def cases.short.Rev.Ord.cmp (self : cases.short.Rev) (other : cases.short.Rev) : Ordering := Id.run do
  let t5 := self.x0
  return compare other.x0 t5

/-- `cases::short::Rev`'s hand-written comparisons, which Lean's instances call -/
instance : Ord cases.short.Rev := ⟨cases.short.Rev.Ord.cmp⟩

deriving instance BEq for cases.short.Rev

def cases.short.Rev.PartialOrd.partial_cmp (self : cases.short.Rev) (other : cases.short.Rev) : (Option Ordering) :=
  (some (cases.short.Rev.Ord.cmp self other) : (Option Ordering))

def cases.short.Id'.Ord.cmp (self : cases.short.Id') (other : cases.short.Id') : Rust.M Ordering := do
  let t5 := self.x0
  unless ¬((2 : UInt8) = (0 : UInt8)) do throw "attempt to divide by zero"
  let t10 := other.x0
  unless ¬((2 : UInt8) = (0 : UInt8)) do throw "attempt to divide by zero"
  let t8 := t10 / 2
  return compare (t5 / 2) t8

def cases.short.Id'.PartialEq.eq (self : cases.short.Id') (other : cases.short.Id') : Rust.M Bool := do
  let d := (← cases.short.Id'.Ord.cmp self other) != .gt
  if d then
    return (← cases.short.Id'.Ord.cmp other self) != .gt
  else
    return false

/-- `cases::short::Id`'s hand-written comparisons, which Lean's instances call -/
instance : BEq cases.short.Id' := ⟨fun a b => Rust.compared (cases.short.Id'.PartialEq.eq a b)⟩
instance : Ord cases.short.Id' := ⟨fun a b => Rust.compared (cases.short.Id'.Ord.cmp a b)⟩

def cases.short.Id'.PartialOrd.partial_cmp (self : cases.short.Id') (other : cases.short.Id') : Rust.M (Option Ordering) := do
  return (some (← cases.short.Id'.Ord.cmp self other) : (Option Ordering))

def cases.short.mixed.closure0 (arg1 : Unit) (r : cases.short.Rev) : UInt8 :=
  r.x0

deriving instance BEq for cases.short.Wrapped

def cases.short.mixed_loop (v : (Array UInt8)) (k : UInt8) (s : (Rust.BTreeSet cases.short.Rev)) (ids : (Array cases.short.Id')) (iter : (List UInt8)) : Rust.M (((Array UInt8) × Bool) × (Bool × (Bool × (Ordering × UInt64)))) := do
  let mut s := s
  let mut ids := ids
  let mut iter := iter
  let r := Rust.listNext iter
  iter := r.1
  let t11 := r.2
  match id t11 with
  | none =>
    let items := ((s.items).map (cases.short.mixed.closure0 ())).toArray
    let first := (v[0]?).getD (0 : UInt8)
    let t39 := ({ x0 := k } : cases.short.Rev)
    let t66 := ({ x0 := first } : cases.short.Id')
    let t53 := (← cases.short.Id'.PartialEq.eq ({ x0 := k } : cases.short.Id') ({ x0 := first } : cases.short.Id'))
    return (((items, s.contains t39), (({ x0 := ({ x0 := k } : cases.short.Rev) } : cases.short.Wrapped) == ({ x0 := ({ x0 := first } : cases.short.Rev) } : cases.short.Wrapped), (t53, ((← cases.short.Id'.Ord.cmp ({ x0 := k } : cases.short.Id') t66), UInt64.ofNat ids.size)))))
  | some x =>
    let r1 := Rust.BTreeSet.insert s ({ x0 := x } : cases.short.Rev)
    s := r1.1
    ids := ids.push ({ x0 := x } : cases.short.Id')
    return (← cases.short.mixed_loop v k s ids iter)
partial_fixpoint

def cases.short.mixed (v : (Array UInt8)) (k : UInt8) : Rust.M (((Array UInt8) × Bool) × (Bool × (Bool × (Ordering × UInt64)))) := do
  let s := (Rust.BTreeSet.empty : (Rust.BTreeSet cases.short.Rev))
  let ids := (#[] : (Array cases.short.Id'))
  let iter := v.toList
  let r2 ← cases.short.mixed_loop v k s ids iter
  return r2

def cases.short.keyed.closure0 (arg1 : (String × String)) : cases.short.Span := Id.run do
  let t4 := arg1.1
  let t5 := arg1.2
  return ({ lo := t4, hi := t5 } : cases.short.Span)

def cases.short.keyed.closure1 (arg1 : Unit) (arg2 : (_root_.fixture_dep.short.Short × UInt8)) : UInt8 := Id.run do
  let v := arg2.2
  return v

def cases.short.keyed_loop (q : String) (lo : String) (hi : String) (m : (Rust.BTreeMap _root_.fixture_dep.short.Short UInt8)) (s : (Rust.BTreeSet _root_.fixture_dep.short.Short)) (iter : (List (UInt64 × _root_.fixture_dep.short.Short))) : Rust.M (((Option UInt8) × Bool) × (Bool × ((Array UInt8) × UInt64))) := do
  let mut m := m
  let mut s := s
  let mut iter := iter
  let r := Rust.listNext iter
  iter := r.1
  let t15 := r.2
  match id t15 with
  | none =>
    let found := (Rust.BTreeMap.getBy (fun k => Rust.compared (_root_.fixture_dep.short.Short.Borrow.borrow k)) m q, Rust.BTreeSet.containsBy (fun k => Rust.compared (_root_.fixture_dep.short.Short.Borrow.borrow k)) s q)
    let t43 := (← _root_.fixture_dep.short.Short.new q)
    let by_key := m.containsKey t43
    let span := (lo, hi)
    let range := cases.short.keyed.closure0 span
    let spanned := ((← Rust.BTreeMap.rangeBy (fun k => Rust.compared (_root_.fixture_dep.short.Short.Borrow.borrow k)) m (cases.short.Span.RangeBounds.start_bound range, cases.short.Span.RangeBounds.end_bound range)).map (cases.short.keyed.closure1 ())).toArray
    let range1 := cases.short.keyed.closure0 span
    return ((found, (by_key, (spanned, (← Rust.BTreeSet.rangeBy (fun k => Rust.compared (_root_.fixture_dep.short.Short.Borrow.borrow k)) s (cases.short.Span.RangeBounds.start_bound range1, cases.short.Span.RangeBounds.end_bound range1)).length.toUInt64))))
  | some t15_0 =>
    let i := t15_0.1
    let k := t15_0.2
    let r1 := Rust.BTreeMap.insert m k (i.toUInt8)
    m := r1.1
    let r2 := Rust.BTreeSet.insert s k
    s := r2.1
    return (← cases.short.keyed_loop q lo hi m s iter)
partial_fixpoint

def cases.short.keyed (keys : (Array _root_.fixture_dep.short.Short)) (q : String) (lo : String) (hi : String) : Rust.M (((Option UInt8) × Bool) × (Bool × ((Array UInt8) × UInt64))) := do
  let m := (Rust.BTreeMap.empty : (Rust.BTreeMap _root_.fixture_dep.short.Short UInt8))
  let s := (Rust.BTreeSet.empty : (Rust.BTreeSet _root_.fixture_dep.short.Short))
  let iter := Rust.enumerate (keys.toList)
  let r3 ← cases.short.keyed_loop q lo hi m s iter
  return r3

def cases.short.keyed_mut.closure0 (arg1 : Unit) (v : UInt8) : (UInt8 × UInt8) := Id.run do
  let mut v := v
  v := Rust.saturatingAdd v 1
  return (v, v)

def cases.short.keyed_mut_loop (keys : (Array _root_.fixture_dep.short.Short)) (q : String) («by» : UInt8) (m : (Rust.BTreeMap _root_.fixture_dep.short.Short UInt8)) (iter : (List (UInt64 × _root_.fixture_dep.short.Short))) : Rust.M (((Option UInt8) × (Option UInt8)) × ((Option UInt8) × (Bool × UInt64))) := do
  let mut m := m
  let mut iter := iter
  let r := Rust.listNext iter
  iter := r.1
  let t13 := r.2
  match id t13 with
  | none =>
    let mut s := Rust.BTreeSet.ofList (keys.toList)
    let t31 := Rust.BTreeMap.getBy (fun k => Rust.compared (_root_.fixture_dep.short.Short.Borrow.borrow k)) m q
    match id t31 with
    | some t31_0 =>
      m := m.setAtBy (fun k => Rust.compared (_root_.fixture_dep.short.Short.Borrow.borrow k)) q ((m.valueAtBy (fun k => Rust.compared (_root_.fixture_dep.short.Short.Borrow.borrow k)) q) ^^^ «by»)
      let mut r2 := (Rust.BTreeMap.getBy (fun k => Rust.compared (_root_.fixture_dep.short.Short.Borrow.borrow k)) m q).map (cases.short.keyed_mut.closure0 ())
      m := if r2.isSome then m.setAtBy (fun k => Rust.compared (_root_.fixture_dep.short.Short.Borrow.borrow k)) q r2.get!.2 else m
      let mut seen := r2.map Prod.fst
      if Rust.BTreeMap.containsKeyBy (fun k => Rust.compared (_root_.fixture_dep.short.Short.Borrow.borrow k)) m q then
        let mut t47 := (← Rust.BTreeMap.indexBy (fun k => Rust.compared (_root_.fixture_dep.short.Short.Borrow.borrow k)) m q)
        let mut «at» := (some t47 : (Option UInt8))
        let mut r3 := Rust.BTreeMap.removeBy (fun k => Rust.compared (_root_.fixture_dep.short.Short.Borrow.borrow k)) m q
        m := r3.1
        let mut t54 := r3.2
        let mut r4 := Rust.BTreeSet.removeBy (fun k => Rust.compared (_root_.fixture_dep.short.Short.Borrow.borrow k)) s q
        s := r4.1
        let mut t58 := r4.2
        let mut t62 := m.len
        let mut t64 := s.len
        return (((seen, «at»), (t54, (t58, (← t62 +? t64)))))
      else
        let mut «at» := (none : (Option UInt8))
        let mut r3 := Rust.BTreeMap.removeBy (fun k => Rust.compared (_root_.fixture_dep.short.Short.Borrow.borrow k)) m q
        m := r3.1
        let mut t54 := r3.2
        let mut r4 := Rust.BTreeSet.removeBy (fun k => Rust.compared (_root_.fixture_dep.short.Short.Borrow.borrow k)) s q
        s := r4.1
        let mut t58 := r4.2
        let mut t62 := m.len
        let mut t64 := s.len
        return (((seen, «at»), (t54, (t58, (← t62 +? t64)))))
    | none =>
      let mut r2 := (Rust.BTreeMap.getBy (fun k => Rust.compared (_root_.fixture_dep.short.Short.Borrow.borrow k)) m q).map (cases.short.keyed_mut.closure0 ())
      m := if r2.isSome then m.setAtBy (fun k => Rust.compared (_root_.fixture_dep.short.Short.Borrow.borrow k)) q r2.get!.2 else m
      let mut seen := r2.map Prod.fst
      if Rust.BTreeMap.containsKeyBy (fun k => Rust.compared (_root_.fixture_dep.short.Short.Borrow.borrow k)) m q then
        let mut t47 := (← Rust.BTreeMap.indexBy (fun k => Rust.compared (_root_.fixture_dep.short.Short.Borrow.borrow k)) m q)
        let mut «at» := (some t47 : (Option UInt8))
        let mut r3 := Rust.BTreeMap.removeBy (fun k => Rust.compared (_root_.fixture_dep.short.Short.Borrow.borrow k)) m q
        m := r3.1
        let mut t54 := r3.2
        let mut r4 := Rust.BTreeSet.removeBy (fun k => Rust.compared (_root_.fixture_dep.short.Short.Borrow.borrow k)) s q
        s := r4.1
        let mut t58 := r4.2
        let mut t62 := m.len
        let mut t64 := s.len
        return (((seen, «at»), (t54, (t58, (← t62 +? t64)))))
      else
        let mut «at» := (none : (Option UInt8))
        let mut r3 := Rust.BTreeMap.removeBy (fun k => Rust.compared (_root_.fixture_dep.short.Short.Borrow.borrow k)) m q
        m := r3.1
        let mut t54 := r3.2
        let mut r4 := Rust.BTreeSet.removeBy (fun k => Rust.compared (_root_.fixture_dep.short.Short.Borrow.borrow k)) s q
        s := r4.1
        let mut t58 := r4.2
        let mut t62 := m.len
        let mut t64 := s.len
        return (((seen, «at»), (t54, (t58, (← t62 +? t64)))))
  | some t13_0 =>
    let i := t13_0.1
    let k := t13_0.2
    let r1 := Rust.BTreeMap.insert m k (i.toUInt8)
    m := r1.1
    return (← cases.short.keyed_mut_loop keys q «by» m iter)
partial_fixpoint

def cases.short.keyed_mut (keys : (Array _root_.fixture_dep.short.Short)) (q : String) («by» : UInt8) : Rust.M (((Option UInt8) × (Option UInt8)) × ((Option UInt8) × (Bool × UInt64))) := do
  let m := (Rust.BTreeMap.empty : (Rust.BTreeMap _root_.fixture_dep.short.Short UInt8))
  let iter := Rust.enumerate (keys.toList)
  let r5 ← cases.short.keyed_mut_loop keys q «by» m iter
  return r5

def sorted.Gathered.Ord.cmp (self : sorted.Gathered) (other : sorted.Gathered) : Ordering := Id.run do
  let t5 := self.x0
  return compare other.x0 t5

/-- `sorted::Gathered`'s hand-written comparisons, which Lean's instances call -/
instance : Ord sorted.Gathered := ⟨sorted.Gathered.Ord.cmp⟩

deriving instance BEq for sorted.Gathered

def sorted.Extended.Ord.cmp (self : sorted.Extended) (other : sorted.Extended) : Ordering := Id.run do
  let t5 := self.x0
  return compare other.x0 t5

/-- `sorted::Extended`'s hand-written comparisons, which Lean's instances call -/
instance : Ord sorted.Extended := ⟨sorted.Extended.Ord.cmp⟩

deriving instance BEq for sorted.Extended

def sorted.Made.Ord.cmp (self : sorted.Made) (other : sorted.Made) : Ordering := Id.run do
  let t5 := self.x0
  return compare other.x0 t5

/-- `sorted::Made`'s hand-written comparisons, which Lean's instances call -/
instance : Ord sorted.Made := ⟨sorted.Made.Ord.cmp⟩

deriving instance BEq for sorted.Made

def cases.short.gathered.closure0 (arg1 : Unit) (x : UInt8) : sorted.Gathered :=
  ({ x0 := x } : sorted.Gathered)

def cases.short.gathered.closure1 (arg1 : Unit) (x : UInt8) : sorted.Extended :=
  ({ x0 := x } : sorted.Extended)

def cases.short.gathered.closure2 (arg1 : Unit) (x : sorted.Gathered) : UInt8 :=
  x.x0

def cases.short.gathered.closure3 (arg1 : Unit) (x : sorted.Extended) : UInt8 :=
  x.x0

def cases.short.gathered.closure4 (arg1 : Unit) (x : sorted.Made) : UInt8 :=
  x.x0

def cases.short.gathered (v : (Array UInt8)) (k : UInt8) : Rust.M ((Array UInt8) × ((Array UInt8) × (Array UInt8))) := do
  let a := Rust.BTreeSet.ofList ((v.toList).map (cases.short.gathered.closure0 ()))
  let mut b := (Rust.BTreeSet.empty : (Rust.BTreeSet sorted.Extended))
  b := b.extend ((v.toList).map (cases.short.gathered.closure1 ()))
  unless ¬((2 : UInt8) = (0 : UInt8)) do throw "attempt to divide by zero"
  unless ¬((3 : UInt8) = (0 : UInt8)) do throw "attempt to divide by zero"
  let c := Rust.BTreeSet.ofList #v[({ x0 := k } : sorted.Made), ({ x0 := k / 2 } : sorted.Made), ({ x0 := k / 3 } : sorted.Made)].toList
  return (((a.items).map (cases.short.gathered.closure2 ())).toArray, (((b.items).map (cases.short.gathered.closure3 ())).toArray, ((c.items).map (cases.short.gathered.closure4 ())).toArray))

def cases.short.Buf.put_from {N : UInt64} (self : (cases.short.Buf N)) («at» : UInt64) (s : (Array UInt8)) : Rust.M (cases.short.Buf N) := do
  let mut self := self
  let range := (← Rust.slice self.x0.toArray «at» (N : UInt64))
  self := { self with x0 := Rust.setRange self.x0 «at» (← Rust.copyFromSlice (Rust.rangeAt self.x0 «at» (N : UInt64)) s) }
  return self

def cases.short.put (a : (Vector UInt8 4)) («at» : UInt8) (s : (Array UInt8)) : Rust.M (Array UInt8) := do
  let mut b := ({ x0 := a } : (cases.short.Buf 4))
  let r ← b.put_from («at».toUInt64) s
  b := r
  return ((b.x0.toArray).toList).toArray

def sorted.holder (x : UInt8) : sorted.Holder :=
  ({ x0 := ({ x0 := x } : sorted.Low) } : sorted.Holder)

def sorted.Low.Ord.cmp (self : sorted.Low) (other : sorted.Low) : Ordering := Id.run do
  let t5 := self.x0
  return compare other.x0 t5

/-- `sorted::Low`'s hand-written comparisons, which Lean's instances call -/
instance : Ord sorted.Low := ⟨sorted.Low.Ord.cmp⟩

deriving instance BEq for sorted.Low

deriving instance BEq for sorted.Holder

def cases.short.held (a : UInt8) (b : UInt8) : (Bool × Ordering) := Id.run do
  let t5 := (sorted.holder a, sorted.holder b)
  let x := t5.1
  let y := t5.2
  let t16 := y.x0
  return (x == y, sorted.Low.Ord.cmp x.x0 t16)

def cases.Cost.raw (self : cases.Cost) : UInt64 :=
  self.x0

end fixture
