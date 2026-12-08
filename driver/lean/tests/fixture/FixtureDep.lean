-- Translated from the `fixture_dep` crate by rust2-lean, which a translated crate calls.
import Rust
import Kio

set_option linter.unusedVariables false
-- Rust's wide tuples need deeper instance searches than Lean's default.
set_option synthInstance.maxSize 1024

namespace fixture_dep

/-- `fixture_dep::Ticks` -/
structure Ticks where
  x0 : UInt64
deriving Repr, DecidableEq, Inhabited, Ord

/-- `fixture_dep::short::Repr` -/
inductive short.Repr' where
  | Inline (len : UInt8) (buf : (Vector UInt8 6))
  | Static (x0 : String)
  | Shared (start : UInt16) (buf : String)
deriving Repr, DecidableEq, Inhabited

/-- `fixture_dep::short::Short` -/
structure short.Short where
  x0 : short.Repr'
deriving Repr, Inhabited

/-- `fixture_dep::short::Tag` -/
inductive short.Tag where
  | Bare
  | Of (x0 : (Array short.Short))
deriving Repr, Inhabited

/-- `fixture_dep::short::Named` -/
structure short.Named where
  name : short.Short
  n : UInt8
deriving Repr, Inhabited

def Ticks.of (i : _root_.kio.clock.instant.Instant) : Ticks :=
  ({ x0 := i.x0 } : Ticks)

def Ticks.checked_add (self : Ticks) (d : Rust.Duration) : (Option Ticks) := Id.run do
  let t4 := Rust.branch ((Rust.tryFrom UInt64 (Rust.Duration.asNanos d)).toOption)
  match t4 with
  | .Continue val =>
    let nanos := val
    return (Rust.checkedAdd self.x0 nanos).map Ticks.mk
  | .Break t4_01 =>
    return (none : (Option Ticks))

def Ticks.get (self : Ticks) : UInt64 :=
  self.x0

def Ticks.saturating_add (self : Ticks) (d : Rust.Duration) : Ticks :=
  (self.checked_add d).getD ({ x0 := (18446744073709551615 : UInt64) } : Ticks)

def Ticks.since (self : Ticks) (earlier : Ticks) : Rust.Duration :=
  ((Rust.checkedSub self.x0 earlier.x0).map Rust.Duration.fromNanos).getD Rust.Duration.ZERO

def larger {T : Type} [Inhabited T] [DecidableEq T] [Ord T] (a : T) (b : T) : T := Id.run do
  if compare a b = .lt then
    return b
  else
    return a

def short.Short.new (s : String) : Rust.M short.Short := do
  if (Rust.strLen s) ≤ 6 then
    let mut buf := Vector.replicate 6 (0 : UInt8)
    let range := (← Rust.slice buf.toArray (0 : UInt64) (Rust.strLen s))
    let t14 := Rust.asBytes s
    buf := Rust.setRange buf (0 : UInt64) (← Rust.copyFromSlice (Rust.rangeAt buf (0 : UInt64) (Rust.strLen s)) t14)
    return ({ x0 := (short.Repr'.Inline ((Rust.strLen s).toUInt8) buf : short.Repr') } : short.Short)
  else
    return ({ x0 := (short.Repr'.Shared (0 : UInt16) s : short.Repr') } : short.Short)

def short.Short.join (a : String) (b : String) : Rust.M short.Short := do
  let t5 := Rust.strLen a
  let t4 := (← t5 +? 1)
  let t8 := Rust.strLen b
  let len := (← t4 +? t8)
  if len ≤ 6 then
    let mut buf := Vector.replicate 6 (0 : UInt8)
    let range := (← Rust.slice buf.toArray (0 : UInt64) (Rust.strLen a))
    let t22 := Rust.asBytes a
    buf := Rust.setRange buf (0 : UInt64) (← Rust.copyFromSlice (Rust.rangeAt buf (0 : UInt64) (Rust.strLen a)) t22)
    let t24 := Rust.strLen a
    unless t24 < 6 do throw s!"index out of bounds: the len is {(6 : UInt64)} but the index is {t24}"
    buf := buf.set! t24.toNat (47 : UInt8)
    let t33 := Rust.strLen a
    let key := ((← t33 +? 1), len).1
    let key1 := ((← t33 +? 1), len).2
    let range1 := (← Rust.slice buf.toArray key key1)
    let t38 := Rust.asBytes b
    buf := Rust.setRange buf key (← Rust.copyFromSlice (Rust.rangeAt buf key key1) t38)
    return ({ x0 := (short.Repr'.Inline (len.toUInt8) buf : short.Repr') } : short.Short)
  else
    let args := (a, b)
    let t63 := args.1
    let t64 := args.2
    let args1 := #v[(Rust.Fmt.str t63), (Rust.Fmt.str t64)]
    let t62 := args1
    let t47 := (← Rust.format (Rust.Fmt.new [.arg, .lit "/", .arg] t62.toList))
    let t45 := t47
    return (← short.Short.new t45)

def short.Short.as_str (self : short.Short) : Rust.M String := do
  let t3 := self.x0
  let mut t2 : String := default
  match t3 with
  | .Inline len t3_1 =>
    let buf := t3_1
    let t10 := (← Rust.sliceTo (buf.toArray) (len.toUInt64))
    let t9 := t10
    let t7 := Rust.strOfUtf8 t9
    t2 := t7
  | .Static s =>
    let t26 := s
    t2 := t26
  | .Shared start t3_11 =>
    let buf1 := t3_11
    let t21 := buf1
    let t19 := (← Rust.strSliceFrom t21 (start.toUInt64))
    let t18 := t19
    t2 := t18
  return t2

def short.Short.shared (self : short.Short) : Rust.M short.Short := do
  let args := ((← self.as_str))
  let t21 := args
  let args1 := #v[(Rust.Fmt.str t21)]
  let t15 := args1
  let padded := (← Rust.format (Rust.Fmt.new [.lit "/", .arg] t15.toList))
  let t19 := padded
  return ({ x0 := (short.Repr'.Shared (1 : UInt16) t19 : short.Repr') } : short.Short)

def short.Short.Ord.cmp (self : short.Short) (other : short.Short) : Rust.M Ordering := do
  let t4 := (← self.as_str)
  let t7 := (← other.as_str)
  return compare t4 t7

def short.Short.PartialEq.eq (self : short.Short) (other : short.Short) : Rust.M Bool := do
  let t3 := (← self.as_str)
  return decide (t3 = (← other.as_str))

/-- `fixture_dep::short::Short`'s hand-written comparisons, which Lean's instances call -/
instance : BEq short.Short := ⟨fun a b => Rust.compared (short.Short.PartialEq.eq a b)⟩
instance : Ord short.Short := ⟨fun a b => Rust.compared (short.Short.Ord.cmp a b)⟩

deriving instance BEq, Ord for short.Tag

deriving instance BEq, Ord for short.Named

def short.Short.Borrow.borrow (self : short.Short) : Rust.M String := do
  let t2 := (← self.as_str)
  return t2

def bodiless.one : UInt8 :=
  (1 : UInt8)

end fixture_dep
