import Std.Tactic.Do

/-!
# Rust

What every rust2-lean translation imports: Rust's panics and loops as a monad, the
integer operations whose overflow Rust checks, and `rust_spec`, which proves a function
returns by stepping through its binds. Lean's own `Std` only, so a translation builds
without Mathlib or any other package.
-/

namespace Rust

open Std.Do

/-- A Rust computation: a value, a panic with its message, or (`none`) a loop that never
ends. Loops are `partial_fixpoint` definitions in it. -/
abbrev M := ExceptT String Option

/-- `m` returns a value that satisfies `p`: it neither panics nor loops forever. -/
def Spec {α : Type} (m : M α) (p : α → Prop) : Prop := ∃ v, m = pure v ∧ p v

/-- A Hoare triple on `m`, which `rust_spec` proves, is a `Spec` where its precondition
holds: `⇓` rules out a panic and a loop that never ends. -/
theorem Spec.of_triple {α : Type} {m : M α} {P : Prop} {p : α → Prop}
    (h : ⦃⌜P⌝⦄ m ⦃⇓ v => ⌜p v⌝⦄) (hp : P) : Spec m p := by
  rcases m with _ | _ | v
  · exact (h hp).elim
  · exact (h hp).elim
  · exact ⟨v, rfl, h hp⟩

/-- The Rust `Clone` operation chosen for a type, including any panic it can raise. -/
class Clone (α : Type) where
  clone : α → M α

/-- Clone the active variant of a Rust `Result`. -/
def cloneResult (ok : α → M α) (err : ε → M ε) : Except ε α → M (Except ε α)
  | .ok a => Except.ok <$> ok a
  | .error e => Except.error <$> err e

/-- Whether `m` returns `v`, for differential tests. -/
def returns {α : Type} [BEq α] (m : M α) (v : α) : Bool :=
  match m.run with
  | some (.ok x) => x == v
  | _ => false

/-- Whether `m` panics, for differential tests. -/
def panics {α : Type} (m : M α) : Bool :=
  match m.run with
  | some (.error _) => true
  | _ => false

/-- A fixed-width integer: its value as an `Int`, and its range. -/
class Scalar (α : Type) extends Add α, Sub α, Mul α where
  val : α → Int
  lo : Int
  hi : Int
  /-- Wrapping conversion from an `Int`, as Rust's `as` casts. -/
  ofInt : Int → α
  val_add (a b : α) : lo ≤ val a + val b → val a + val b ≤ hi → val (a + b) = val a + val b
  val_sub (a b : α) : lo ≤ val a - val b → val a - val b ≤ hi → val (a - b) = val a - val b
  val_mul (a b : α) : lo ≤ val a * val b → val a * val b ≤ hi → val (a * b) = val a * val b

export Scalar (val)

/-- `a + b`, panicking where Rust's overflow check does. -/
def add {α : Type} [Scalar α] (a b : α) : M α :=
  if Scalar.lo α ≤ val a + val b ∧ val a + val b ≤ Scalar.hi α then pure (a + b)
  else throw "attempt to add with overflow"

/-- `a - b`, panicking where Rust's overflow check does. -/
def sub {α : Type} [Scalar α] (a b : α) : M α :=
  if Scalar.lo α ≤ val a - val b ∧ val a - val b ≤ Scalar.hi α then pure (a - b)
  else throw "attempt to subtract with overflow"

/-- `a * b`, panicking where Rust's overflow check does. -/
def mul {α : Type} [Scalar α] (a b : α) : M α :=
  if Scalar.lo α ≤ val a * val b ∧ val a * val b ≤ Scalar.hi α then pure (a * b)
  else throw "attempt to multiply with overflow"

@[inherit_doc] infixl:65 " +? " => add
@[inherit_doc] infixl:65 " -? " => sub
@[inherit_doc] infixl:70 " *? " => mul

/-- `a as β`: wrapping, as Rust's integer casts are. -/
def cast {α : Type} (β : Type) [Scalar α] [Scalar β] (a : α) : β := Scalar.ofInt (val a)

/-- `β::try_from(a)` between integers: the value if `β` holds it, else `TryFromIntError`,
which holds nothing. -/
def tryFrom {α : Type} (β : Type) [Scalar α] [Scalar β] (a : α) : Except Unit β :=
  if Scalar.lo β ≤ val a ∧ val a ≤ Scalar.hi β then .ok (Scalar.ofInt (val a)) else .error ()

/-- `a +? b` returns `a + b` where the sum is in range. -/
@[spec] theorem add_spec {α : Type} [Scalar α] (a b : α) :
    ⦃⌜Scalar.lo α ≤ val a + val b ∧ val a + val b ≤ Scalar.hi α⌝⦄ (a +? b) ⦃⇓ r => ⌜r = a + b⌝⦄ := by
  intro (h : _ ∧ _)
  simp only [add, h, and_self, ↓reduceIte]
  exact (rfl : a + b = a + b)

/-- `a -? b` returns `a - b` where the difference is in range. -/
@[spec] theorem sub_spec {α : Type} [Scalar α] (a b : α) :
    ⦃⌜Scalar.lo α ≤ val a - val b ∧ val a - val b ≤ Scalar.hi α⌝⦄ (a -? b) ⦃⇓ r => ⌜r = a - b⌝⦄ := by
  intro (h : _ ∧ _)
  simp only [sub, h, and_self, ↓reduceIte]
  exact (rfl : a - b = a - b)

/-- `a *? b` returns `a * b` where the product is in range. -/
@[spec] theorem mul_spec {α : Type} [Scalar α] (a b : α) :
    ⦃⌜Scalar.lo α ≤ val a * val b ∧ val a * val b ≤ Scalar.hi α⌝⦄ (a *? b) ⦃⇓ r => ⌜r = a * b⌝⦄ := by
  intro (h : _ ∧ _)
  simp only [mul, h, and_self, ↓reduceIte]
  exact (rfl : a * b = a * b)

macro "unsigned_scalar" t:ident bits:num : command =>
  `(instance : Scalar $t where
      val x := (x.toNat : Int)
      lo := 0
      hi := 2 ^ $bits - 1
      ofInt i := $(Lean.mkIdent (t.getId ++ `ofNat)) (i % 2 ^ $bits).toNat
      val_add a b _ h := by
        have := $(Lean.mkIdent (t.getId ++ `toNat_add)) a b
        omega
      val_sub a b l _ := by
        have hle : b ≤ a := ($(Lean.mkIdent (t.getId ++ `le_iff_toNat_le))).mpr (by omega)
        have := $(Lean.mkIdent (t.getId ++ `toNat_sub_of_le)) a b hle
        omega
      val_mul a b _ h := by
        have := $(Lean.mkIdent (t.getId ++ `toNat_mul)) a b
        have : (a.toNat * b.toNat : Int) = ((a.toNat * b.toNat : Nat) : Int) := by push_cast; rfl
        omega)

macro "signed_scalar" t:ident bits:num : command =>
  `(instance : Scalar $t where
      val x := x.toInt
      lo := -2 ^ ($bits - 1)
      hi := 2 ^ ($bits - 1) - 1
      ofInt i := $(Lean.mkIdent (t.getId ++ `ofInt)) i
      val_add a b l h := by
        rw [$(Lean.mkIdent (t.getId ++ `toInt_add)):ident, Int.bmod_eq_of_le] <;> omega
      val_sub a b l h := by
        rw [$(Lean.mkIdent (t.getId ++ `toInt_sub)):ident, Int.bmod_eq_of_le] <;> omega
      val_mul a b l h := by
        rw [$(Lean.mkIdent (t.getId ++ `toInt_mul)):ident, Int.bmod_eq_of_le] <;> omega)

/-- `u128`, as Lean has no 128-bit integer: its bits. Arithmetic wraps, as `+` on Lean's
fixed-width integers does; `+?` and the like check it as Rust does. -/
structure UInt128 where
  toBitVec : BitVec 128
deriving DecidableEq, Inhabited

namespace UInt128
def ofNat (n : Nat) : UInt128 := ⟨BitVec.ofNat 128 n⟩
def toNat (x : UInt128) : Nat := x.toBitVec.toNat
instance {n : Nat} : OfNat UInt128 n := ⟨ofNat n⟩
instance : Add UInt128 := ⟨fun a b => ⟨a.toBitVec + b.toBitVec⟩⟩
instance : Sub UInt128 := ⟨fun a b => ⟨a.toBitVec - b.toBitVec⟩⟩
instance : Mul UInt128 := ⟨fun a b => ⟨a.toBitVec * b.toBitVec⟩⟩
instance : Div UInt128 := ⟨fun a b => ⟨a.toBitVec / b.toBitVec⟩⟩
instance : Mod UInt128 := ⟨fun a b => ⟨a.toBitVec % b.toBitVec⟩⟩
instance : AndOp UInt128 := ⟨fun a b => ⟨a.toBitVec &&& b.toBitVec⟩⟩
instance : OrOp UInt128 := ⟨fun a b => ⟨a.toBitVec ||| b.toBitVec⟩⟩
instance : XorOp UInt128 := ⟨fun a b => ⟨a.toBitVec ^^^ b.toBitVec⟩⟩
instance : Complement UInt128 := ⟨fun a => ⟨~~~a.toBitVec⟩⟩
instance : HShiftLeft UInt128 UInt128 UInt128 := ⟨fun a b => ⟨a.toBitVec <<< (b.toNat % 128)⟩⟩
instance : HShiftRight UInt128 UInt128 UInt128 := ⟨fun a b => ⟨a.toBitVec >>> (b.toNat % 128)⟩⟩
instance : LT UInt128 := ⟨fun a b => a.toNat < b.toNat⟩
instance : LE UInt128 := ⟨fun a b => a.toNat ≤ b.toNat⟩
instance (a b : UInt128) : Decidable (a < b) := inferInstanceAs (Decidable (a.toNat < b.toNat))
instance (a b : UInt128) : Decidable (a ≤ b) := inferInstanceAs (Decidable (a.toNat ≤ b.toNat))
instance : Ord UInt128 := ⟨fun a b => compare a.toNat b.toNat⟩
instance : Min UInt128 := minOfLe
instance : Max UInt128 := maxOfLe
instance : Repr UInt128 := ⟨fun x _ => repr x.toNat⟩
instance : ToString UInt128 := ⟨fun x => toString x.toNat⟩
end UInt128

/-- `i128`: its bits, as two's complement. `/` and `%` truncate, as Rust's do. -/
structure Int128 where
  toBitVec : BitVec 128
deriving DecidableEq, Inhabited

namespace Int128
def ofInt (i : Int) : Int128 := ⟨BitVec.ofInt 128 i⟩
def toInt (x : Int128) : Int := x.toBitVec.toInt
instance {n : Nat} : OfNat Int128 n := ⟨⟨BitVec.ofNat 128 n⟩⟩
instance : Neg Int128 := ⟨fun a => ⟨-a.toBitVec⟩⟩
instance : Add Int128 := ⟨fun a b => ⟨a.toBitVec + b.toBitVec⟩⟩
instance : Sub Int128 := ⟨fun a b => ⟨a.toBitVec - b.toBitVec⟩⟩
instance : Mul Int128 := ⟨fun a b => ⟨a.toBitVec * b.toBitVec⟩⟩
instance : Div Int128 := ⟨fun a b => ⟨a.toBitVec.sdiv b.toBitVec⟩⟩
instance : Mod Int128 := ⟨fun a b => ⟨a.toBitVec.srem b.toBitVec⟩⟩
instance : AndOp Int128 := ⟨fun a b => ⟨a.toBitVec &&& b.toBitVec⟩⟩
instance : OrOp Int128 := ⟨fun a b => ⟨a.toBitVec ||| b.toBitVec⟩⟩
instance : XorOp Int128 := ⟨fun a b => ⟨a.toBitVec ^^^ b.toBitVec⟩⟩
instance : Complement Int128 := ⟨fun a => ⟨~~~a.toBitVec⟩⟩
instance : HShiftLeft Int128 Int128 Int128 := ⟨fun a b => ⟨a.toBitVec <<< (b.toBitVec.toNat % 128)⟩⟩
instance : HShiftRight Int128 Int128 Int128 := ⟨fun a b => ⟨a.toBitVec.sshiftRight (b.toBitVec.toNat % 128)⟩⟩
instance : LT Int128 := ⟨fun a b => a.toInt < b.toInt⟩
instance : LE Int128 := ⟨fun a b => a.toInt ≤ b.toInt⟩
instance (a b : Int128) : Decidable (a < b) := inferInstanceAs (Decidable (a.toInt < b.toInt))
instance (a b : Int128) : Decidable (a ≤ b) := inferInstanceAs (Decidable (a.toInt ≤ b.toInt))
instance : Ord Int128 := ⟨fun a b => compare a.toInt b.toInt⟩
instance : Min Int128 := minOfLe
instance : Max Int128 := maxOfLe
instance : Repr Int128 := ⟨fun x _ => repr x.toInt⟩
instance : ToString Int128 := ⟨fun x => toString x.toInt⟩
end Int128

/-- `core::ops::ControlFlow`, which `?` matches on. -/
inductive ControlFlow (β γ : Type) where
  | Continue (x0 : γ)
  | Break (x0 : β)
deriving Repr, DecidableEq, BEq

instance {β γ : Type} [Inhabited γ] : Inhabited (ControlFlow β γ) := ⟨.Continue default⟩

/-- `Option`'s `?`: the value, or the `None` to return. -/
def branch {α : Type} : Option α → ControlFlow (Option Empty) α
  | some v => .Continue v
  | none => .Break none

/-- `checked_add` on an unsigned integer. -/
def checkedAdd {α : Type} [Scalar α] (a b : α) : Option α :=
  if val a + val b ≤ Scalar.hi α then some (a + b) else none

/-- `checked_sub` on an unsigned integer. -/
def checkedSub {α : Type} [Scalar α] (a b : α) : Option α :=
  if Scalar.lo α ≤ val a - val b then some (a - b) else none

/-- `saturating_add`: the sum, clamped to the type's range. -/
def saturatingAdd {α : Type} [Scalar α] (a b : α) : α :=
  Scalar.ofInt (max (Scalar.lo α) (min (Scalar.hi α) (val a + val b)))

/-- `saturating_sub`: the difference, clamped to the type's range. -/
def saturatingSub {α : Type} [Scalar α] (a b : α) : α :=
  Scalar.ofInt (max (Scalar.lo α) (min (Scalar.hi α) (val a - val b)))

/-- `std::cmp::Reverse`: the value, ordered the other way. -/
structure Reverse (α : Type) where
  x0 : α
deriving Repr, DecidableEq, BEq, Inhabited

/-- Clone the value inside `Reverse`. -/
def Reverse.cloneM (f : α → M α) (x : Reverse α) : M (Reverse α) :=
  Reverse.mk <$> f x.x0

instance {α : Type} [Ord α] : Ord (Reverse α) where
  compare a b := compare b.x0 a.x0

/-- Tuples order lexicographically, as Rust's do. -/
instance {α β : Type} [Ord α] [Ord β] : Ord (α × β) := lexOrd

instance : Ord Unit where
  compare _ _ := .eq

/-- `Ord::max` on an order Lean derives: `b` unless `a` is greater, as Rust picks. -/
def ordMax {α : Type} [Ord α] (a b : α) : α := if compare a b == .gt then a else b

/-- `Ord::min` on an order Lean derives: `a` unless it is greater, as Rust picks. -/
def ordMin {α : Type} [Ord α] (a b : α) : α := if compare a b == .gt then b else a

/-- `std::time::Duration`: whole seconds, and the nanoseconds past them, always below a
second. Ordered as Rust's derive orders it, seconds first. -/
structure Duration where
  secs : UInt64
  nanos : UInt32
deriving Repr, DecidableEq, Inhabited, Ord

namespace Duration

/-- `Duration::ZERO`. -/
def ZERO : Duration := ⟨0, 0⟩

/-- `Duration::MAX`. -/
def MAX : Duration := ⟨0xFFFFFFFFFFFFFFFF, 999999999⟩

/-- The whole duration in nanoseconds. -/
def toNanos (d : Duration) : Nat := d.secs.toNat * 1000000000 + d.nanos.toNat

/-- The duration `n` nanoseconds long, or `none` past `Duration::MAX`. -/
def ofNanos? (n : Nat) : Option Duration :=
  if n / 1000000000 < 2 ^ 64 then some ⟨(n / 1000000000).toUInt64, (n % 1000000000).toUInt32⟩
  else none

/-- `Duration::from_secs`. -/
def fromSecs (s : UInt64) : Duration := ⟨s, 0⟩

/-- `Duration::from_millis`. -/
def fromMillis (ms : UInt64) : Duration := ⟨ms / 1000, (ms % 1000).toUInt32 * 1000000⟩

/-- `Duration::from_nanos`. -/
def fromNanos (ns : UInt64) : Duration := ⟨ns / 1000000000, (ns % 1000000000).toUInt32⟩

/-- `Duration::checked_add`. -/
def checkedAdd (a b : Duration) : Option Duration := ofNanos? (a.toNanos + b.toNanos)

/-- `Duration::checked_sub`. -/
def checkedSub (a b : Duration) : Option Duration :=
  if b.toNanos ≤ a.toNanos then ofNanos? (a.toNanos - b.toNanos) else none

/-- `Duration::checked_mul`. -/
def checkedMul (a : Duration) (n : UInt32) : Option Duration := ofNanos? (a.toNanos * n.toNat)

/-- `Duration::saturating_add`. -/
def saturatingAdd (a b : Duration) : Duration := (checkedAdd a b).getD MAX

/-- `Duration::saturating_sub`. -/
def saturatingSub (a b : Duration) : Duration := (checkedSub a b).getD ZERO

/-- `Duration::saturating_mul`. -/
def saturatingMul (a : Duration) (n : UInt32) : Duration := (checkedMul a n).getD MAX

/-- `Duration::as_nanos`, which never overflows a `u128`. -/
def asNanos (d : Duration) : UInt128 := UInt128.ofNat d.toNanos

/-- `Duration::as_micros`. -/
def asMicros (d : Duration) : UInt128 := UInt128.ofNat (d.toNanos / 1000)

/-- `Duration::as_millis`. -/
def asMillis (d : Duration) : UInt128 := UInt128.ofNat (d.toNanos / 1000000)

end Duration

/-- `VecDeque`: its items, front first. -/
structure VecDeque (α : Type) where
  items : List α
deriving Repr, DecidableEq, BEq, Inhabited, Ord

namespace VecDeque

/-- Clone the items from front to back. -/
def cloneM (f : α → M α) (q : VecDeque α) : M (VecDeque α) :=
  VecDeque.mk <$> q.items.mapM f

/-- `VecDeque::new`. -/
def empty {α : Type} : VecDeque α := ⟨[]⟩

/-- `VecDeque::push_back`. -/
def pushBack {α : Type} (d : VecDeque α) (x : α) : VecDeque α := ⟨d.items ++ [x]⟩

/-- `VecDeque::pop_front`: the queue, and the item it took. -/
def popFront {α : Type} (d : VecDeque α) : VecDeque α × Option α := (⟨d.items.drop 1⟩, d.items.head?)

end VecDeque

/-- `Option::expect` and `unwrap`: the value, or a panic with `msg`. -/
def expect {α : Type} (o : Option α) (msg : String) : M α :=
  match o with
  | some x => pure x
  | none => throw msg

/-- `Option::ok_or`. -/
def okOr {α ε : Type} (o : Option α) (e : ε) : Except ε α :=
  match o with
  | some x => .ok x
  | none => .error e

/-- `Result`'s `?`: the value, or the error to return. -/
def branchExcept {α ε : Type} : Except ε α → ControlFlow (Except ε Empty) α
  | .ok v => .Continue v
  | .error e => .Break (.error e)

/-- What `Result`'s `?` returns with the error it took. -/
def fromResidualExcept {α ε : Type} : Except ε Empty → Except ε α
  | .error e => .error e
  | .ok v => nomatch v

/-- `Option::unwrap_or_default` with a `Default` that may panic, made only for `none`. -/
def getDM {α : Type} (o : Option α) (f : Unit → M α) : M α :=
  match o with
  | some x => pure x
  | none => f ()

/-- `Option::get_or_insert_default` with a `Default` that may panic: the `Option` after. -/
def getOrInsertWithM {α : Type} (o : Option α) (f : Unit → M α) : M (Option α) :=
  some <$> getDM o f

/-- `Option::and_then` with a closure that may panic and returns a `&mut` into what `o` points
at: its value and the keys its lens reads, or `default` for `none`, whose lens is never read. -/
def lensM {α β : Type} [Inhabited β] (o : Option α) (f : α → M β) : M β :=
  match o with
  | some x => f x
  | none => pure default

/-- `Option::is_some_and` with a closure that may panic. -/
def isSomeAndM {α : Type} (o : Option α) (f : α → M Bool) : M Bool :=
  match o with
  | some x => f x
  | none => pure false

/-- `Option::map` with a closure that may panic. -/
def mapM {α β : Type} (o : Option α) (f : α → M β) : M (Option β) :=
  match o with
  | some x => some <$> f x
  | none => pure none

/-- `Option::and_then` with a closure that may panic. -/
def bindM {α β : Type} (o : Option α) (f : α → M (Option β)) : M (Option β) :=
  match o with
  | some x => f x
  | none => pure none

/-- `Option::is_none_or` with a closure that may panic. -/
def isNoneOrM {α : Type} (o : Option α) (f : α → M Bool) : M Bool :=
  match o with
  | some x => f x
  | none => pure true

/-- `Option::map_or` with a closure that may panic. -/
def mapOrM {α β : Type} (o : Option α) (d : β) (f : α → M β) : M β :=
  match o with
  | some x => f x
  | none => pure d

/-- `Option::or_else` with a closure that may panic, run only for `none`. -/
def orElseM {α : Type} (o : Option α) (f : Unit → M (Option α)) : M (Option α) :=
  match o with
  | some x => pure (some x)
  | none => f ()

/-- `Option::filter` with a closure that may panic. -/
def filterM {α : Type} (o : Option α) (f : α → M Bool) : M (Option α) :=
  match o with
  | some x => do pure (if ← f x then some x else none)
  | none => pure none

/-- What a hand-written `PartialEq`, `Ord`, or `Borrow` returns where Lean needs it pure: in
the `BEq` and `Ord` instances that maps and derived comparisons call, and a lookup by a borrowed
key. Such a comparison panics only on a value its type's own invariant rules out, such as
moq-net's `Path` sliced outside its buffer, so `default` stands in for that panic. -/
def compared {α : Type} [Inhabited α] (m : M α) : α :=
  match m.run with
  | some (.ok v) => v
  | _ => default

/-- `Option::zip`. -/
def zip {α β : Type} : Option α → Option β → Option (α × β)
  | some a, some b => some (a, b)
  | _, _ => none

/-- `bool::then` with a closure that may panic, run only for `true`. -/
def thenM {α : Type} (b : Bool) (f : Unit → M α) : M (Option α) :=
  if b then some <$> f () else pure none

/-- `&s[..e]`, panicking as Rust's range index does. -/
def sliceTo {α : Type} (s : Array α) (e : UInt64) : M (Array α) :=
  if e.toNat ≤ s.size then pure (s.extract 0 e.toNat)
  else throw s!"range end index {e} out of range for slice of length {s.size}"

/-- `&s[b..]`, panicking as Rust's range index does. -/
def sliceFrom {α : Type} (s : Array α) (b : UInt64) : M (Array α) :=
  if b.toNat ≤ s.size then pure (s.extract b.toNat s.size)
  else throw s!"range start index {b} out of range for slice of length {s.size}"

/-- `&s[b..e]`, panicking as Rust's range index does. -/
def slice {α : Type} (s : Array α) (b e : UInt64) : M (Array α) :=
  if b.toNat > s.size then throw s!"range start index {b} out of range for slice of length {s.size}"
  else if e.toNat > s.size then throw s!"range end index {e} out of range for slice of length {s.size}"
  else if b > e then throw s!"slice index starts at {b} but ends at {e}"
  else pure (s.extract b.toNat e.toNat)

/-- `v[b..e]` of an array, read through the `&mut` that `index_mut` made after checking the
range. -/
def rangeAt {α : Type} {n : Nat} (v : Vector α n) (b e : UInt64) : Array α :=
  v.toArray.extract b.toNat e.toNat

/-- `v` with `w` written from index `b`, as a write through `index_mut`'s `&mut` to `v[b..e]`,
which holds as many items as `w`. -/
def setRange {α : Type} [Inhabited α] {n : Nat} (v : Vector α n) (b : UInt64) (w : Array α) : Vector α n :=
  Vector.ofFn fun i => if b.toNat ≤ i.val ∧ i.val < b.toNat + w.size then w[i.val - b.toNat]! else v[i]

/-- What `slice::copy_from_slice` leaves in `dst`: `src`, panicking as Rust's does when their
lengths differ. -/
def copyFromSlice {α : Type} (dst src : Array α) : M (Array α) :=
  if dst.size = src.size then pure src
  else throw s!"copy_from_slice: source slice length ({src.size}) does not match destination slice length ({dst.size})"

/-! Strings. A `str` is a Lean `String`, which holds UTF-8 exactly, and Rust's byte indices
are its byte positions. -/

/-- `str::len`: its length in bytes. -/
def strLen (s : String) : UInt64 := s.utf8ByteSize.toUInt64

/-- `str::as_bytes`. -/
def asBytes (s : String) : Array UInt8 := s.toUTF8.data

/-- `str::from_utf8_unchecked` of bytes the translation showed are UTF-8 wherever they are
made, so the fallback, which no byte string Rust can make reaches, never panics where Rust has
undefined behavior. -/
def strOfUtf8 (b : Array UInt8) : String := (String.fromUTF8? ⟨b⟩).getD ""

/-- Whether byte `i` of `s` begins a character or ends `s`, as `str::is_char_boundary`. -/
def charBoundary (s : String) (i : Nat) : Bool :=
  i == 0 || i == s.utf8ByteSize || (i < s.utf8ByteSize && s.toUTF8.get! i &&& 0xC0 != 0x80)

/-- The non-ASCII characters whose `Debug` is a `\u{..}` escape, as half-open ranges of code
points: the grapheme extenders and those Rust does not print, as the toolchain's `core` has
them. `lean-fixture` checks them against native Rust. -/
def debugEscaped : Array (Nat × Nat) := #[
  (0x80, 0xa1), (0xad, 0xae), (0x300, 0x370), (0x378, 0x37a), (0x380, 0x384), (0x38b, 0x38c), (0x38d, 0x38e), (0x3a2, 0x3a3),
  (0x483, 0x48a), (0x530, 0x531), (0x557, 0x558), (0x590, 0x5be), (0x5bf, 0x5c0), (0x5c1, 0x5c3), (0x5c4, 0x5c6), (0x5c7, 0x5d0),
  (0x5eb, 0x5ef), (0x5f5, 0x606), (0x610, 0x61b), (0x61c, 0x61d), (0x64b, 0x660), (0x670, 0x671), (0x6d6, 0x6de), (0x6df, 0x6e5),
  (0x6e7, 0x6e9), (0x6ea, 0x6ee), (0x70e, 0x710), (0x711, 0x712), (0x730, 0x74d), (0x7a6, 0x7b1), (0x7b2, 0x7c0), (0x7eb, 0x7f4),
  (0x7fb, 0x7fe), (0x816, 0x81a), (0x81b, 0x824), (0x825, 0x828), (0x829, 0x830), (0x83f, 0x840), (0x859, 0x85e), (0x85f, 0x860),
  (0x86b, 0x870), (0x890, 0x8a0), (0x8ca, 0x903), (0x93a, 0x93b), (0x93c, 0x93d), (0x941, 0x949), (0x94d, 0x94e), (0x951, 0x958),
  (0x962, 0x964), (0x981, 0x982), (0x984, 0x985), (0x98d, 0x98f), (0x991, 0x993), (0x9a9, 0x9aa), (0x9b1, 0x9b2), (0x9b3, 0x9b6),
  (0x9ba, 0x9bd), (0x9be, 0x9bf), (0x9c1, 0x9c7), (0x9c9, 0x9cb), (0x9cd, 0x9ce), (0x9cf, 0x9dc), (0x9de, 0x9df), (0x9e2, 0x9e6),
  (0x9fe, 0xa03), (0xa04, 0xa05), (0xa0b, 0xa0f), (0xa11, 0xa13), (0xa29, 0xa2a), (0xa31, 0xa32), (0xa34, 0xa35), (0xa37, 0xa38),
  (0xa3a, 0xa3e), (0xa41, 0xa59), (0xa5d, 0xa5e), (0xa5f, 0xa66), (0xa70, 0xa72), (0xa75, 0xa76), (0xa77, 0xa83), (0xa84, 0xa85),
  (0xa8e, 0xa8f), (0xa92, 0xa93), (0xaa9, 0xaaa), (0xab1, 0xab2), (0xab4, 0xab5), (0xaba, 0xabd), (0xac1, 0xac9), (0xaca, 0xacb),
  (0xacd, 0xad0), (0xad1, 0xae0), (0xae2, 0xae6), (0xaf2, 0xaf9), (0xafa, 0xb02), (0xb04, 0xb05), (0xb0d, 0xb0f), (0xb11, 0xb13),
  (0xb29, 0xb2a), (0xb31, 0xb32), (0xb34, 0xb35), (0xb3a, 0xb3d), (0xb3e, 0xb40), (0xb41, 0xb47), (0xb49, 0xb4b), (0xb4d, 0xb5c),
  (0xb5e, 0xb5f), (0xb62, 0xb66), (0xb78, 0xb83), (0xb84, 0xb85), (0xb8b, 0xb8e), (0xb91, 0xb92), (0xb96, 0xb99), (0xb9b, 0xb9c),
  (0xb9d, 0xb9e), (0xba0, 0xba3), (0xba5, 0xba8), (0xbab, 0xbae), (0xbba, 0xbbf), (0xbc0, 0xbc1), (0xbc3, 0xbc6), (0xbc9, 0xbca),
  (0xbcd, 0xbd0), (0xbd1, 0xbe6), (0xbfb, 0xc01), (0xc04, 0xc05), (0xc0d, 0xc0e), (0xc11, 0xc12), (0xc29, 0xc2a), (0xc3a, 0xc3d),
  (0xc3e, 0xc41), (0xc45, 0xc58), (0xc5b, 0xc5c), (0xc5e, 0xc60), (0xc62, 0xc66), (0xc70, 0xc77), (0xc81, 0xc82), (0xc8d, 0xc8e),
  (0xc91, 0xc92), (0xca9, 0xcaa), (0xcb4, 0xcb5), (0xcba, 0xcbd), (0xcbf, 0xcc1), (0xcc2, 0xcc3), (0xcc5, 0xcdc), (0xcdf, 0xce0),
  (0xce2, 0xce6), (0xcf0, 0xcf1), (0xcf4, 0xd02), (0xd0d, 0xd0e), (0xd11, 0xd12), (0xd3b, 0xd3d), (0xd3e, 0xd3f), (0xd41, 0xd46),
  (0xd49, 0xd4a), (0xd4d, 0xd4e), (0xd50, 0xd54), (0xd57, 0xd58), (0xd62, 0xd66), (0xd80, 0xd82), (0xd84, 0xd85), (0xd97, 0xd9a),
  (0xdb2, 0xdb3), (0xdbc, 0xdbd), (0xdbe, 0xdc0), (0xdc7, 0xdd0), (0xdd2, 0xdd8), (0xddf, 0xde6), (0xdf0, 0xdf2), (0xdf5, 0xe01),
  (0xe31, 0xe32), (0xe34, 0xe3f), (0xe47, 0xe4f), (0xe5c, 0xe81), (0xe83, 0xe84), (0xe85, 0xe86), (0xe8b, 0xe8c), (0xea4, 0xea5),
  (0xea6, 0xea7), (0xeb1, 0xeb2), (0xeb4, 0xebd), (0xebe, 0xec0), (0xec5, 0xec6), (0xec7, 0xed0), (0xeda, 0xedc), (0xee0, 0xf00),
  (0xf18, 0xf1a), (0xf35, 0xf36), (0xf37, 0xf38), (0xf39, 0xf3a), (0xf48, 0xf49), (0xf6d, 0xf7f), (0xf80, 0xf85), (0xf86, 0xf88),
  (0xf8d, 0xfbe), (0xfc6, 0xfc7), (0xfcd, 0xfce), (0xfdb, 0x1000), (0x102d, 0x1031), (0x1032, 0x1038), (0x1039, 0x103b), (0x103d, 0x103f),
  (0x1058, 0x105a), (0x105e, 0x1061), (0x1071, 0x1075), (0x1082, 0x1083), (0x1085, 0x1087), (0x108d, 0x108e), (0x109d, 0x109e), (0x10c6, 0x10c7),
  (0x10c8, 0x10cd), (0x10ce, 0x10d0), (0x115f, 0x1161), (0x1249, 0x124a), (0x124e, 0x1250), (0x1257, 0x1258), (0x1259, 0x125a), (0x125e, 0x1260),
  (0x1289, 0x128a), (0x128e, 0x1290), (0x12b1, 0x12b2), (0x12b6, 0x12b8), (0x12bf, 0x12c0), (0x12c1, 0x12c2), (0x12c6, 0x12c8), (0x12d7, 0x12d8),
  (0x1311, 0x1312), (0x1316, 0x1318), (0x135b, 0x1360), (0x137d, 0x1380), (0x139a, 0x13a0), (0x13f6, 0x13f8), (0x13fe, 0x1400), (0x1680, 0x1681),
  (0x169d, 0x16a0), (0x16f9, 0x1700), (0x1712, 0x171f), (0x1732, 0x1735), (0x1737, 0x1740), (0x1752, 0x1760), (0x176d, 0x176e), (0x1771, 0x1780),
  (0x17b4, 0x17b6), (0x17b7, 0x17be), (0x17c6, 0x17c7), (0x17c9, 0x17d4), (0x17dd, 0x17e0), (0x17ea, 0x17f0), (0x17fa, 0x1800), (0x180b, 0x1810),
  (0x181a, 0x1820), (0x1879, 0x1880), (0x1885, 0x1887), (0x18a9, 0x18aa), (0x18ab, 0x18b0), (0x18f6, 0x1900), (0x191f, 0x1923), (0x1927, 0x1929),
  (0x192c, 0x1930), (0x1932, 0x1933), (0x1939, 0x1940), (0x1941, 0x1944), (0x196e, 0x1970), (0x1975, 0x1980), (0x19ac, 0x19b0), (0x19ca, 0x19d0),
  (0x19db, 0x19de), (0x1a17, 0x1a19), (0x1a1b, 0x1a1e), (0x1a56, 0x1a57), (0x1a58, 0x1a61), (0x1a62, 0x1a63), (0x1a65, 0x1a6d), (0x1a73, 0x1a80),
  (0x1a8a, 0x1a90), (0x1a9a, 0x1aa0), (0x1aae, 0x1b04), (0x1b34, 0x1b3e), (0x1b42, 0x1b45), (0x1b4d, 0x1b4e), (0x1b6b, 0x1b74), (0x1b80, 0x1b82),
  (0x1ba2, 0x1ba6), (0x1ba8, 0x1bae), (0x1be6, 0x1be7), (0x1be8, 0x1bea), (0x1bed, 0x1bee), (0x1bef, 0x1bfc), (0x1c2c, 0x1c34), (0x1c36, 0x1c3b),
  (0x1c4a, 0x1c4d), (0x1c8b, 0x1c90), (0x1cbb, 0x1cbd), (0x1cc8, 0x1cd3), (0x1cd4, 0x1ce1), (0x1ce2, 0x1ce9), (0x1ced, 0x1cee), (0x1cf4, 0x1cf5),
  (0x1cf8, 0x1cfa), (0x1cfb, 0x1d00), (0x1dc0, 0x1e00), (0x1f16, 0x1f18), (0x1f1e, 0x1f20), (0x1f46, 0x1f48), (0x1f4e, 0x1f50), (0x1f58, 0x1f59),
  (0x1f5a, 0x1f5b), (0x1f5c, 0x1f5d), (0x1f5e, 0x1f5f), (0x1f7e, 0x1f80), (0x1fb5, 0x1fb6), (0x1fc5, 0x1fc6), (0x1fd4, 0x1fd6), (0x1fdc, 0x1fdd),
  (0x1ff0, 0x1ff2), (0x1ff5, 0x1ff6), (0x1fff, 0x2010), (0x2028, 0x2030), (0x205f, 0x2070), (0x2072, 0x2074), (0x20c5, 0x2100), (0x218c, 0x2190),
  (0x242a, 0x2440), (0x244b, 0x2460), (0x2b74, 0x2b76), (0x2cef, 0x2cf2), (0x2cf4, 0x2cf9), (0x2d26, 0x2d27), (0x2d28, 0x2d2d), (0x2d2e, 0x2d30),
  (0x2d68, 0x2d6f), (0x2d71, 0x2d80), (0x2d97, 0x2da0), (0x2da7, 0x2da8), (0x2daf, 0x2db0), (0x2db7, 0x2db8), (0x2dbf, 0x2dc0), (0x2dc7, 0x2dc8),
  (0x2dcf, 0x2dd0), (0x2dd7, 0x2dd8), (0x2ddf, 0x2e00), (0x2e5e, 0x2e60), (0x2e64, 0x2e80), (0x2e9a, 0x2e9b), (0x2ef4, 0x2f00), (0x2fd6, 0x2ff0),
  (0x3000, 0x3001), (0x302a, 0x3030), (0x3040, 0x3041), (0x3097, 0x309b), (0x3100, 0x3105), (0x3130, 0x3131), (0x3164, 0x3165), (0x318f, 0x3190),
  (0x31e6, 0x31ef), (0x321f, 0x3220), (0xa48d, 0xa490), (0xa4c7, 0xa4d0), (0xa62c, 0xa640), (0xa66f, 0xa673), (0xa674, 0xa67e), (0xa69e, 0xa6a0),
  (0xa6f0, 0xa6f2), (0xa6f8, 0xa700), (0xa7de, 0xa7e2), (0xa7e3, 0xa7f1), (0xa802, 0xa803), (0xa806, 0xa807), (0xa80b, 0xa80c), (0xa825, 0xa827),
  (0xa82c, 0xa830), (0xa83a, 0xa840), (0xa878, 0xa880), (0xa8c4, 0xa8ce), (0xa8da, 0xa8f2), (0xa8ff, 0xa900), (0xa926, 0xa92e), (0xa947, 0xa952),
  (0xa953, 0xa95f), (0xa97d, 0xa983), (0xa9b3, 0xa9b4), (0xa9b6, 0xa9ba), (0xa9bc, 0xa9be), (0xa9c0, 0xa9c1), (0xa9ce, 0xa9cf), (0xa9da, 0xa9de),
  (0xa9e5, 0xa9e6), (0xa9ff, 0xaa00), (0xaa29, 0xaa2f), (0xaa31, 0xaa33), (0xaa35, 0xaa40), (0xaa43, 0xaa44), (0xaa4c, 0xaa4d), (0xaa4e, 0xaa50),
  (0xaa5a, 0xaa5c), (0xaa7c, 0xaa7d), (0xaab0, 0xaab1), (0xaab2, 0xaab5), (0xaab7, 0xaab9), (0xaabe, 0xaac0), (0xaac1, 0xaac2), (0xaac3, 0xaadb),
  (0xaaec, 0xaaee), (0xaaf6, 0xab01), (0xab07, 0xab09), (0xab0f, 0xab11), (0xab17, 0xab20), (0xab27, 0xab28), (0xab2f, 0xab30), (0xab6e, 0xab70),
  (0xabe5, 0xabe6), (0xabe8, 0xabe9), (0xabed, 0xabf0), (0xabfa, 0xac00), (0xd7a4, 0xd7b0), (0xd7c7, 0xd7cb), (0xd7fc, 0xf900), (0xfa6e, 0xfa70),
  (0xfada, 0xfb00), (0xfb07, 0xfb13), (0xfb18, 0xfb1d), (0xfb1e, 0xfb1f), (0xfb37, 0xfb38), (0xfb3d, 0xfb3e), (0xfb3f, 0xfb40), (0xfb42, 0xfb43),
  (0xfb45, 0xfb46), (0xfdd0, 0xfdf0), (0xfe00, 0xfe10), (0xfe1a, 0xfe30), (0xfe53, 0xfe54), (0xfe67, 0xfe68), (0xfe6c, 0xfe70), (0xfe75, 0xfe76),
  (0xfefd, 0xff01), (0xffa0, 0xffa1), (0xffbf, 0xffc2), (0xffc8, 0xffca), (0xffd0, 0xffd2), (0xffd8, 0xffda), (0xffdd, 0xffe0), (0xffe7, 0xffe8),
  (0xffef, 0xfffc), (0xfffe, 0x10000), (0x1000c, 0x1000d), (0x10027, 0x10028), (0x1003b, 0x1003c), (0x1003e, 0x1003f), (0x1004e, 0x10050), (0x1005e, 0x10080),
  (0x100fb, 0x10100), (0x10103, 0x10107), (0x10134, 0x10137), (0x1018f, 0x10190), (0x1019d, 0x101a0), (0x101a1, 0x101d0), (0x101fd, 0x10280), (0x1029d, 0x102a0),
  (0x102d1, 0x102e1), (0x102fc, 0x10300), (0x10324, 0x1032d), (0x1034b, 0x10350), (0x10376, 0x10380), (0x1039e, 0x1039f), (0x103c4, 0x103c8), (0x103d6, 0x10400),
  (0x1049e, 0x104a0), (0x104aa, 0x104b0), (0x104d4, 0x104d8), (0x104fc, 0x10500), (0x10528, 0x10530), (0x10564, 0x1056f), (0x1057b, 0x1057c), (0x1058b, 0x1058c),
  (0x10593, 0x10594), (0x10596, 0x10597), (0x105a2, 0x105a3), (0x105b2, 0x105b3), (0x105ba, 0x105bb), (0x105bd, 0x105c0), (0x105f4, 0x10600), (0x10737, 0x10740),
  (0x10756, 0x10760), (0x10768, 0x10780), (0x10786, 0x10787), (0x107b1, 0x107b2), (0x107c0, 0x10800), (0x10806, 0x10808), (0x10809, 0x1080a), (0x10836, 0x10837),
  (0x10839, 0x1083c), (0x1083d, 0x1083f), (0x10856, 0x10857), (0x1089f, 0x108a7), (0x108b0, 0x108e0), (0x108f3, 0x108f4), (0x108f6, 0x108fb), (0x1091c, 0x1091f),
  (0x1093a, 0x1093f), (0x1095a, 0x10980), (0x109b8, 0x109bc), (0x109d0, 0x109d2), (0x10a01, 0x10a10), (0x10a14, 0x10a15), (0x10a18, 0x10a19), (0x10a36, 0x10a40),
  (0x10a49, 0x10a50), (0x10a59, 0x10a60), (0x10aa0, 0x10ac0), (0x10ae5, 0x10aeb), (0x10af7, 0x10b00), (0x10b36, 0x10b39), (0x10b56, 0x10b58), (0x10b73, 0x10b78),
  (0x10b92, 0x10b99), (0x10b9d, 0x10ba9), (0x10bb0, 0x10c00), (0x10c49, 0x10c80), (0x10cb3, 0x10cc0), (0x10cf3, 0x10cfa), (0x10d24, 0x10d30), (0x10d3a, 0x10d40),
  (0x10d66, 0x10d6e), (0x10d86, 0x10d8e), (0x10d90, 0x10e60), (0x10e7f, 0x10e80), (0x10eaa, 0x10ead), (0x10eae, 0x10eb0), (0x10eb2, 0x10ec2), (0x10ec8, 0x10ec9),
  (0x10ecb, 0x10ed0), (0x10eef, 0x10f00), (0x10f28, 0x10f30), (0x10f46, 0x10f51), (0x10f5a, 0x10f70), (0x10f82, 0x10f86), (0x10f8a, 0x10fb0), (0x10fcc, 0x10fe0),
  (0x10ff7, 0x11000), (0x11001, 0x11002), (0x11038, 0x11047), (0x1104e, 0x11052), (0x11070, 0x11071), (0x11073, 0x11075), (0x11076, 0x11082), (0x110b3, 0x110b7),
  (0x110b9, 0x110bb), (0x110bd, 0x110be), (0x110c2, 0x110d0), (0x110e9, 0x110f0), (0x110fa, 0x11103), (0x11127, 0x1112c), (0x1112d, 0x11136), (0x11148, 0x11150),
  (0x11173, 0x11174), (0x11177, 0x11182), (0x111b6, 0x111bf), (0x111c0, 0x111c1), (0x111c9, 0x111cd), (0x111cf, 0x111d0), (0x111e0, 0x111e1), (0x111f5, 0x11200),
  (0x11212, 0x11213), (0x1122f, 0x11232), (0x11234, 0x11238), (0x1123e, 0x1123f), (0x11241, 0x11280), (0x11287, 0x11288), (0x11289, 0x1128a), (0x1128e, 0x1128f),
  (0x1129e, 0x1129f), (0x112aa, 0x112b0), (0x112df, 0x112e0), (0x112e3, 0x112f0), (0x112fa, 0x11302), (0x11304, 0x11305), (0x1130d, 0x1130f), (0x11311, 0x11313),
  (0x11329, 0x1132a), (0x11331, 0x11332), (0x11334, 0x11335), (0x1133a, 0x1133d), (0x1133e, 0x1133f), (0x11340, 0x11341), (0x11345, 0x11347), (0x11349, 0x1134b),
  (0x1134d, 0x11350), (0x11351, 0x1135d), (0x11364, 0x11380), (0x1138a, 0x1138b), (0x1138c, 0x1138e), (0x1138f, 0x11390), (0x113b6, 0x113b7), (0x113b8, 0x113b9),
  (0x113bb, 0x113ca), (0x113cb, 0x113cc), (0x113ce, 0x113d1), (0x113d2, 0x113d3), (0x113d6, 0x113d7), (0x113d9, 0x11400), (0x11438, 0x11440), (0x11442, 0x11445),
  (0x11446, 0x11447), (0x1145c, 0x1145d), (0x1145e, 0x1145f), (0x11462, 0x11480), (0x114b0, 0x114b1), (0x114b3, 0x114b9), (0x114ba, 0x114bb), (0x114bd, 0x114be),
  (0x114bf, 0x114c1), (0x114c2, 0x114c4), (0x114c8, 0x114d0), (0x114da, 0x11580), (0x115af, 0x115b0), (0x115b2, 0x115b8), (0x115bc, 0x115be), (0x115bf, 0x115c1),
  (0x115dc, 0x11600), (0x11633, 0x1163b), (0x1163d, 0x1163e), (0x1163f, 0x11641), (0x11645, 0x11650), (0x1165a, 0x11660), (0x1166d, 0x11680), (0x116ab, 0x116ac),
  (0x116ad, 0x116ae), (0x116b0, 0x116b8), (0x116ba, 0x116c0), (0x116ca, 0x116d0), (0x116e4, 0x11700), (0x1171b, 0x1171e), (0x1171f, 0x11720), (0x11722, 0x11726),
  (0x11727, 0x11730), (0x11747, 0x11800), (0x1182f, 0x11838), (0x11839, 0x1183b), (0x1183c, 0x118a0), (0x118f3, 0x118ff), (0x11907, 0x11909), (0x1190a, 0x1190c),
  (0x11914, 0x11915), (0x11917, 0x11918), (0x11930, 0x11931), (0x11936, 0x11937), (0x11939, 0x1193f), (0x11943, 0x11944), (0x11947, 0x11950), (0x1195a, 0x119a0),
  (0x119a8, 0x119aa), (0x119d4, 0x119dc), (0x119e0, 0x119e1), (0x119e5, 0x11a00), (0x11a01, 0x11a0b), (0x11a33, 0x11a39), (0x11a3b, 0x11a3f), (0x11a47, 0x11a50),
  (0x11a51, 0x11a57), (0x11a59, 0x11a5c), (0x11a8a, 0x11a97), (0x11a98, 0x11a9a), (0x11aa3, 0x11ab0), (0x11af9, 0x11b00), (0x11b0b, 0x11b61), (0x11b62, 0x11b65),
  (0x11b66, 0x11b67), (0x11b68, 0x11bc0), (0x11be2, 0x11bf0), (0x11bfa, 0x11c00), (0x11c09, 0x11c0a), (0x11c30, 0x11c3e), (0x11c3f, 0x11c40), (0x11c46, 0x11c50),
  (0x11c6d, 0x11c70), (0x11c90, 0x11ca9), (0x11caa, 0x11cb1), (0x11cb2, 0x11cb4), (0x11cb5, 0x11d00), (0x11d07, 0x11d08), (0x11d0a, 0x11d0b), (0x11d31, 0x11d46),
  (0x11d47, 0x11d50), (0x11d5a, 0x11d60), (0x11d66, 0x11d67), (0x11d69, 0x11d6a), (0x11d8f, 0x11d93), (0x11d95, 0x11d96), (0x11d97, 0x11d98), (0x11d99, 0x11da0),
  (0x11daa, 0x11db0), (0x11ddc, 0x11de0), (0x11dea, 0x11df1), (0x11df2, 0x11ee0), (0x11ef3, 0x11ef5), (0x11ef9, 0x11f02), (0x11f11, 0x11f12), (0x11f36, 0x11f3e),
  (0x11f40, 0x11f43), (0x11f5a, 0x11fb0), (0x11fb1, 0x11fc0), (0x11ff2, 0x11fff), (0x1239a, 0x12400), (0x12544, 0x12550), (0x12687, 0x12f90), (0x12ff3, 0x13000),
  (0x13430, 0x13441), (0x13447, 0x13460), (0x143fb, 0x14400), (0x14647, 0x16100), (0x1611e, 0x1612a), (0x1612d, 0x16130), (0x1613a, 0x16800), (0x16a39, 0x16a40),
  (0x16a5f, 0x16a60), (0x16a6a, 0x16a6e), (0x16abf, 0x16ac0), (0x16aca, 0x16ad0), (0x16aee, 0x16af5), (0x16af6, 0x16b00), (0x16b30, 0x16b37), (0x16b46, 0x16b50),
  (0x16b5a, 0x16b5b), (0x16b62, 0x16b63), (0x16b78, 0x16b7d), (0x16b90, 0x16d40), (0x16d7a, 0x16e40), (0x16e9b, 0x16ea0), (0x16eb9, 0x16ebb), (0x16ed4, 0x16f00),
  (0x16f4b, 0x16f50), (0x16f88, 0x16f93), (0x16fa0, 0x16fe0), (0x16fe4, 0x16ff2), (0x16ff7, 0x17000), (0x18cdb, 0x18cff), (0x18d21, 0x18d80), (0x18df3, 0x18e00),
  (0x19192, 0x191a0), (0x191d3, 0x1aff0), (0x1aff4, 0x1aff5), (0x1affc, 0x1affd), (0x1afff, 0x1b000), (0x1b129, 0x1b132), (0x1b133, 0x1b150), (0x1b153, 0x1b155),
  (0x1b156, 0x1b164), (0x1b169, 0x1b170), (0x1b2fc, 0x1bc00), (0x1bc6b, 0x1bc70), (0x1bc7d, 0x1bc80), (0x1bc89, 0x1bc90), (0x1bc9a, 0x1bc9c), (0x1bc9d, 0x1bc9f),
  (0x1bca0, 0x1cc00), (0x1ccfd, 0x1cd00), (0x1ceb4, 0x1ceba), (0x1ced1, 0x1ced2), (0x1ced5, 0x1cedd), (0x1cefe, 0x1cf50), (0x1cfc4, 0x1d000), (0x1d0f6, 0x1d100),
  (0x1d127, 0x1d129), (0x1d165, 0x1d16a), (0x1d16d, 0x1d183), (0x1d185, 0x1d18c), (0x1d1aa, 0x1d1ae), (0x1d242, 0x1d245), (0x1d246, 0x1d253), (0x1d25b, 0x1d25d),
  (0x1d25f, 0x1d260), (0x1d280, 0x1d2c0), (0x1d2d4, 0x1d2e0), (0x1d2f4, 0x1d300), (0x1d357, 0x1d360), (0x1d379, 0x1d400), (0x1d455, 0x1d456), (0x1d49d, 0x1d49e),
  (0x1d4a0, 0x1d4a2), (0x1d4a3, 0x1d4a5), (0x1d4a7, 0x1d4a9), (0x1d4ad, 0x1d4ae), (0x1d4ba, 0x1d4bb), (0x1d4bc, 0x1d4bd), (0x1d4c4, 0x1d4c5), (0x1d506, 0x1d507),
  (0x1d50b, 0x1d50d), (0x1d515, 0x1d516), (0x1d51d, 0x1d51e), (0x1d53a, 0x1d53b), (0x1d53f, 0x1d540), (0x1d545, 0x1d546), (0x1d547, 0x1d54a), (0x1d551, 0x1d552),
  (0x1d6a7, 0x1d6a8), (0x1d7cc, 0x1d7ce), (0x1da00, 0x1da37), (0x1da3b, 0x1da6d), (0x1da75, 0x1da76), (0x1da84, 0x1da85), (0x1da8c, 0x1db00), (0x1db1d, 0x1df00),
  (0x1df82, 0x1df90), (0x1df97, 0x1dfcd), (0x1e000, 0x1e030), (0x1e06e, 0x1e100), (0x1e12d, 0x1e137), (0x1e13e, 0x1e140), (0x1e14a, 0x1e14e), (0x1e150, 0x1e290),
  (0x1e2ae, 0x1e2c0), (0x1e2ec, 0x1e2f0), (0x1e2fa, 0x1e2ff), (0x1e300, 0x1e4d0), (0x1e4ec, 0x1e4f0), (0x1e4fa, 0x1e5d0), (0x1e5ee, 0x1e5f0), (0x1e5fb, 0x1e5ff),
  (0x1e600, 0x1e6c0), (0x1e6df, 0x1e6e0), (0x1e6e3, 0x1e6e4), (0x1e6e6, 0x1e6e7), (0x1e6ee, 0x1e6f0), (0x1e6f5, 0x1e6fe), (0x1e700, 0x1e7e0), (0x1e7e7, 0x1e7e8),
  (0x1e7ec, 0x1e7ed), (0x1e7ef, 0x1e7f0), (0x1e7ff, 0x1e800), (0x1e8c5, 0x1e8c7), (0x1e8d0, 0x1e900), (0x1e944, 0x1e94b), (0x1e94c, 0x1e950), (0x1e95a, 0x1e95e),
  (0x1e960, 0x1ec71), (0x1ecb5, 0x1ed01), (0x1ed3e, 0x1ee00), (0x1ee04, 0x1ee05), (0x1ee20, 0x1ee21), (0x1ee23, 0x1ee24), (0x1ee25, 0x1ee27), (0x1ee28, 0x1ee29),
  (0x1ee33, 0x1ee34), (0x1ee38, 0x1ee39), (0x1ee3a, 0x1ee3b), (0x1ee3c, 0x1ee42), (0x1ee43, 0x1ee47), (0x1ee48, 0x1ee49), (0x1ee4a, 0x1ee4b), (0x1ee4c, 0x1ee4d),
  (0x1ee50, 0x1ee51), (0x1ee53, 0x1ee54), (0x1ee55, 0x1ee57), (0x1ee58, 0x1ee59), (0x1ee5a, 0x1ee5b), (0x1ee5c, 0x1ee5d), (0x1ee5e, 0x1ee5f), (0x1ee60, 0x1ee61),
  (0x1ee63, 0x1ee64), (0x1ee65, 0x1ee67), (0x1ee6b, 0x1ee6c), (0x1ee73, 0x1ee74), (0x1ee78, 0x1ee79), (0x1ee7d, 0x1ee7e), (0x1ee7f, 0x1ee80), (0x1ee8a, 0x1ee8b),
  (0x1ee9c, 0x1eea1), (0x1eea4, 0x1eea5), (0x1eeaa, 0x1eeab), (0x1eebc, 0x1eef0), (0x1eef2, 0x1f000), (0x1f02c, 0x1f030), (0x1f094, 0x1f0a0), (0x1f0af, 0x1f0b1),
  (0x1f0c0, 0x1f0c1), (0x1f0d0, 0x1f0d1), (0x1f0f6, 0x1f100), (0x1f1af, 0x1f1e6), (0x1f203, 0x1f210), (0x1f23c, 0x1f240), (0x1f249, 0x1f250), (0x1f252, 0x1f260),
  (0x1f266, 0x1f300), (0x1f6da, 0x1f6dc), (0x1f6ed, 0x1f6f0), (0x1f6fd, 0x1f700), (0x1f7dc, 0x1f7e0), (0x1f7ec, 0x1f7f0), (0x1f80c, 0x1f810), (0x1f848, 0x1f850),
  (0x1f85a, 0x1f860), (0x1f888, 0x1f890), (0x1f8ae, 0x1f8b0), (0x1f8bc, 0x1f8c0), (0x1f8c2, 0x1f8d0), (0x1f8d9, 0x1f900), (0x1fa58, 0x1fa60), (0x1fa6e, 0x1fa70),
  (0x1fa7d, 0x1fa80), (0x1fac7, 0x1fac8), (0x1fac9, 0x1facc), (0x1fade, 0x1fadf), (0x1faec, 0x1faef), (0x1fafb, 0x1fb00), (0x1fb93, 0x1fb94), (0x1fbfb, 0x20000),
  (0x2a6e0, 0x2a700), (0x2b81f, 0x2b820), (0x2ceae, 0x2ceb0), (0x2ebe1, 0x2ebf0), (0x2ee5e, 0x2f800), (0x2fa1e, 0x30000), (0x3134b, 0x31350), (0x3347a, 0x3d000),
  (0x3fc40, 0x110000)
]

/-- A non-ASCII character as Rust's `Debug` shows it, which is all a `str` index's panic names. -/
def charDebug (c : Char) : String :=
  if debugEscaped.any fun r => r.1 ≤ c.toNat && c.toNat < r.2 then
    "'\\u{" ++ String.ofList (Nat.toDigits 16 c.toNat) ++ "}'"
  else "'" ++ c.toString ++ "'"

/-- The panic of `&s[b..e]` where `b` or `e` is past the end, they are backwards, or one falls
inside a character, as `core`'s `slice_error_fail` words it. -/
def strSliceFail (s : String) (b e : Nat) : String :=
  let len := s.utf8ByteSize
  if b > len then s!"start byte index {b} is out of bounds for string of length {len}"
  else if e > len then s!"end byte index {e} is out of bounds for string of length {len}"
  else if b > e then s!"byte range starts at {b} but ends at {e}"
  else
    let (side, i) := if charBoundary s b then ("end", e) else ("start", b)
    let floor := ((List.range (i + 1)).reverse.find? (charBoundary s ·)).getD 0
    let ceil := ((List.range' i (len + 1 - i)).find? (charBoundary s ·)).getD len
    s!"{side} byte index {i} is not a char boundary; it is inside \
      {charDebug (String.Pos.Raw.get s ⟨floor⟩)} (bytes {floor}..{ceil} of string)"

/-- `&s[b..e]`, panicking as Rust's `str` index does. -/
def strSlice (s : String) (b e : UInt64) : M String :=
  if b ≤ e ∧ charBoundary s b.toNat ∧ charBoundary s e.toNat then
    pure (String.Pos.Raw.extract s ⟨b.toNat⟩ ⟨e.toNat⟩)
  else throw (strSliceFail s b.toNat e.toNat)

/-- `&s[..e]`, which Rust checks as `&s[0..e]`. -/
def strSliceTo (s : String) (e : UInt64) : M String := strSlice s 0 e

/-- `&s[b..]`, which Rust checks as `&s[b..s.len()]`. -/
def strSliceFrom (s : String) (b : UInt64) : M String := strSlice s b (strLen s)

/-- The byte index of the first `c` among `cs`, the characters of a string from byte `i` on. -/
def findChar (c : Char) : List Char → Nat → Option Nat
  | [], _ => none
  | x :: xs, i => if x = c then some i else findChar c xs (i + x.utf8Size)

/-- `str::find` of a character: the byte index it first starts at. -/
def strFind (s : String) (c : Char) : Option UInt64 := (findChar c s.toList 0).map (·.toUInt64)

/-- What a `Display` impl's `fmt`, a `fmt::Arguments`, or one of its arguments writes: from
the text a `Formatter` holds, whether it failed, and the text after. The `Formatter` is the
text alone, since a placeholder with options is refused. -/
abbrev Fmt := String → M (Except Unit Unit × String)

namespace Fmt

/-- Writing `s`, as `Display` of a `str` with no options and `Formatter::write_str` do. -/
def str (s : String) : Fmt := fun out => pure (.ok (), out ++ s)

/-- A piece of a `fmt::Arguments` template: text, or a placeholder for the next argument. -/
inductive Piece where
  | lit (s : String)
  | arg

/-- `fmt::Arguments::new`: its pieces in order, each placeholder writing the next argument,
stopping at the first that fails, as `fmt::write`. The translation passes as many arguments
as placeholders. -/
def new : List Piece → List Fmt → Fmt
  | [], _, out => pure (.ok (), out)
  | .lit s :: ps, args, out => new ps args (out ++ s)
  | .arg :: ps, a :: args, out => do
    let (r, out) ← a out
    match r with
    | .error e => pure (.error e, out)
    | .ok () => new ps args out
  | .arg :: _, [], out => pure (.ok (), out)

end Fmt

/-- `alloc::fmt::format`, which panics where a `Display` impl failed, since the `String` it
writes to never does. -/
def format (a : Fmt) : M String := do
  let (r, s) ← a ""
  match r with
  | .ok () => pure s
  | .error () =>
    throw "a formatting trait implementation returned an error when the underlying stream did not: Error"

/-- A `panic!`'s message: what its arguments write, which only `std`'s `Display` impls do, so
nothing fails. -/
def panicMessage (a : Fmt) : M String := do
  pure (← a "").2

/-- `Iterator::next` on a `Range`, as its bounds: the range after, and the item. -/
def rangeNext {α : Type} [Scalar α] (r : α × α) : (α × α) × Option α :=
  if val r.1 < val r.2 then ((r.1 + Scalar.ofInt 1, r.2), some r.1) else (r, none)

/-! Iterators. A std iterator is the list of the items it yields, eagerly made when every
closure its adaptors run is pure. Otherwise the list holds, for each item of its source, the
action that makes what that item becomes (`Lazy`), so a panic happens only when a consumer
reaches that item, as Rust's laziness has it. -/

/-- `slice::windows`: each run of `n` neighbours, in order. -/
def windows {α : Type} (s : Array α) (n : UInt64) : M (List (Array α)) :=
  if n = 0 then throw "window size must be non-zero"
  else pure ((List.range (s.size + 1 - n.toNat)).map fun i => s.extract i (i + n.toNat))

/-- A nonzero window size returns one slice at each start where the whole window fits. -/
@[spec] theorem windows_spec {α : Type} (s : Array α) (n : UInt64) (h : n ≠ 0)
    (Q : PostCond (List (Array α)) _) :
    ⦃Q.1 ((List.range (s.size + 1 - n.toNat)).map fun i => s.extract i (i + n.toNat))⦄
    windows s n ⦃Q⦄ := by
  simp only [windows, h, ↓reduceIte]
  exact Std.Do.Spec.pure

/-- Each returned window has the requested size. -/
theorem window_size {α : Type} {s : Array α} {n : Nat} (hn : 0 < n)
    {w : Array α} (hw : w ∈ (List.range (s.size + 1 - n)).map (fun i => s.extract i (i + n))) :
    w.size = n := by
  obtain ⟨i, hi, rfl⟩ := List.mem_map.mp hw
  have := List.mem_range.mp hi
  rw [Array.size_extract]
  omega

/-- `Iterator::enumerate`. -/
def enumerate {α : Type} (l : List α) : List (UInt64 × α) :=
  (List.range l.length).zip l |>.map fun (i, x) => (i.toUInt64, x)

/-- An integer `Range`'s items, from its start up to before its end. -/
def rangeItems {α : Type} [Scalar α] (r : α × α) : List α :=
  (List.range (val r.2 - val r.1).toNat).map fun (i : Nat) => Scalar.ofInt (val r.1 + i)

/-- An integer `RangeInclusive`'s items, from its start up to its end, or none once exhausted. -/
def rangeInclusiveItems {α : Type} [Scalar α] (r : α × α × Bool) : List α :=
  if r.2.2 then [] else
  (List.range (val r.2.1 + 1 - val r.1).toNat).map fun (i : Nat) => Scalar.ofInt (val r.1 + i)

/-- What one item of an iterator becomes once a consumer reaches it, by actions that may
panic: none where a filter drops it, one, or a run of several from a flat map. -/
abbrev Lazy (α : Type) := Unit → M (List α)

/-- An item that cannot panic, among ones that may. -/
def ready {α : Type} (a : α) : Lazy α := fun _ => pure [a]

/-- Items already made, as items still to make. -/
def lazy {α : Type} (l : List α) : List (Lazy α) := l.map ready

/-- `f` on each item in order, the lists it makes joined, in a loop that holds no stack. -/
def flatMapM {α β : Type} (f : α → M (List β)) (l : List α) : M (List β) :=
  go l []
where
  go : List α → List β → M (List β)
    | [], acc => pure acc.reverse
    | x :: r, acc => do go r ((← f x).reverseAux acc)

/-- Make every item, in order: what a consumer that reads each, such as `collect`, runs. -/
def run {α : Type} (l : List (Lazy α)) : M (List α) := flatMapM (· ()) l

/-- An adaptor over items still to make: `f` makes what each item becomes. -/
def lazyStep {α β : Type} (f : α → M (List β)) (l : List (Lazy α)) : List (Lazy β) :=
  l.map fun t _ => do flatMapM f (← t ())

/-- `Iterator::map`. -/
def lazyMap {α β : Type} (f : α → M β) : List (Lazy α) → List (Lazy β) :=
  lazyStep fun a => do pure [← f a]

/-- Mapping ready items with a returning action yields the same thunks as mapping the values. -/
@[spec] theorem lazyMap_ready {α β : Type} (f : α → M β) (g : α → β) (xs : List α)
    (h : ∀ x ∈ xs, Spec (f x) (· = g x)) :
    lazyMap f (lazy xs) = lazy (xs.map g) := by
  induction xs with
  | nil => rfl
  | cons x xs ih =>
    obtain ⟨_, hx, rfl⟩ := h x (by simp)
    rw [show lazyMap f (lazy (x :: xs)) = _ :: lazyMap f (lazy xs) from rfl]
    rw [ih (by simpa using fun y hy => h y (List.mem_cons_of_mem x hy))]
    change (fun _ => flatMapM (fun a => do pure [← f a]) [x]) :: _ = _
    simp [flatMapM, flatMapM.go, hx, lazy]
    rfl

/-- `Iterator::filter`. -/
def lazyFilter {α : Type} (p : α → M Bool) : List (Lazy α) → List (Lazy α) :=
  lazyStep fun a => do pure (if ← p a then [a] else [])

/-- `Iterator::filter_map`. -/
def lazyFilterMap {α β : Type} (f : α → M (Option β)) : List (Lazy α) → List (Lazy β) :=
  lazyStep fun a => do pure (← f a).toList

/-- `Iterator::flat_map` and `flatten`: `f` makes what an item becomes, and `items` lists it. -/
def lazyFlatMap {α β γ : Type} (f : α → M β) (items : β → List γ) : List (Lazy α) → List (Lazy γ) :=
  lazyStep fun a => do pure (items (← f a))

/-- `Iterator::rev`: the items from the back, a run's too. -/
def lazyRev {α : Type} (l : List (Lazy α)) : List (Lazy α) :=
  l.reverse.map fun t _ => List.reverse <$> t ()

/-- `Iterator::any`, making items only until one passes. -/
def lazyAny {α : Type} (g : α → M Bool) : List (Lazy α) → M Bool
  | [] => pure false
  | t :: r => do if ← (← t ()).anyM g then pure true else lazyAny g r

/-- A pure predicate over ready items returns the ordinary existential test on their values. -/
@[spec] theorem lazyAny_spec {α : Type} (g : α → Bool) (xs : List α) (Q : PostCond Bool _) :
    ⦃Q.1 (xs.any g)⦄ lazyAny (pure ∘ g) (lazy xs) ⦃Q⦄ := by
  have run : lazyAny (pure ∘ g) (lazy xs) = pure (xs.any g) := by
    induction xs with
    | nil => rfl
    | cons x xs ih =>
      change lazyAny (pure ∘ g) (ready x :: lazy xs) = pure ((x :: xs).any g)
      cases hx : g x <;> simp [lazyAny, ready, List.anyM, hx, ih]
  rw [run]
  exact Std.Do.Spec.pure

/-- `Iterator::all`, making items only until one fails. -/
def lazyAll {α : Type} (g : α → M Bool) : List (Lazy α) → M Bool
  | [] => pure true
  | t :: r => do if ← (← t ()).allM g then lazyAll g r else pure false

/-- `Iterator::any` with a closure that changes what it captures, `s`, which it returns after
its result: whether an item passed, and `s` after the last call. -/
def anyState {α σ : Type} (f : σ → α → Bool × σ) (s : σ) : List α → Bool × σ
  | [] => (false, s)
  | x :: r => let p := f s x; if p.1 then (true, p.2) else anyState f p.2 r

/-- `Iterator::all` with a closure that changes what it captures, as `anyState`. -/
def allState {α σ : Type} (f : σ → α → Bool × σ) (s : σ) : List α → Bool × σ
  | [] => (true, s)
  | x :: r => let p := f s x; if p.1 then allState f p.2 r else (false, p.2)

/-- `anyState` with a closure that may panic. -/
def anyStateM {α σ : Type} (f : σ → α → M (Bool × σ)) (s : σ) : List α → M (Bool × σ)
  | [] => pure (false, s)
  | x :: r => do let p ← f s x; if p.1 then pure (true, p.2) else anyStateM f p.2 r

/-- `allState` with a closure that may panic. -/
def allStateM {α σ : Type} (f : σ → α → M (Bool × σ)) (s : σ) : List α → M (Bool × σ)
  | [] => pure (true, s)
  | x :: r => do let p ← f s x; if p.1 then allStateM f p.2 r else pure (false, p.2)

/-- `anyStateM` over lazy items, making them only until one passes. -/
def lazyAnyState {α σ : Type} (f : σ → α → M (Bool × σ)) (s : σ) : List (Lazy α) → M (Bool × σ)
  | [] => pure (false, s)
  | t :: r => do
    let p ← anyStateM f s (← t ())
    if p.1 then pure p else lazyAnyState f p.2 r

/-- `allStateM` over lazy items, making them only until one fails. -/
def lazyAllState {α σ : Type} (f : σ → α → M (Bool × σ)) (s : σ) : List (Lazy α) → M (Bool × σ)
  | [] => pure (true, s)
  | t :: r => do
    let p ← allStateM f s (← t ())
    if p.1 then lazyAllState f p.2 r else pure p

/-- `Iterator::find`, making items only until one passes. -/
def lazyFind {α : Type} (g : α → M Bool) : List (Lazy α) → M (Option α)
  | [] => pure none
  | t :: r => do
    match ← (← t ()).findM? g with
    | some x => pure (some x)
    | none => lazyFind g r

/-- `Iterator::find_map`, making items only until `f` maps one to `some`. -/
def lazyFindMap {α β : Type} (f : α → M (Option β)) : List (Lazy α) → M (Option β)
  | [] => pure none
  | t :: r => do
    match ← (← t ()).findSomeM? f with
    | some x => pure (some x)
    | none => lazyFindMap f r

/-- `Iterator::position` from the `n`th item, the rest of a run `xs` first, making items only
until one passes. -/
def lazyPositionFrom {α : Type} (g : α → M Bool) : Nat → List α → List (Lazy α) → M (Option UInt64)
  | n, x :: xs, r => do if ← g x then pure (some n.toUInt64) else lazyPositionFrom g (n + 1) xs r
  | n, [], t :: r => do lazyPositionFrom g n (← t ()) r
  | _, [], [] => pure none
termination_by _ xs r => (r.length, xs.length)

/-- `Iterator::position`, making items only until one passes. -/
def lazyPosition {α : Type} (g : α → M Bool) (l : List (Lazy α)) : M (Option UInt64) :=
  lazyPositionFrom g 0 [] l

/-- A fold over every item, each made as the fold reaches it. -/
def lazyFold {α β : Type} (f : β → α → M β) (b : β) : List (Lazy α) → M β
  | [] => pure b
  | t :: r => do lazyFold f (← (← t ()).foldlM f b) r

/-- `Iterator::sum` of integers, panicking on overflow as Rust's checked build does. -/
def sum {α : Type} [Scalar α] (l : List α) : M α := l.foldlM (· +? ·) (Scalar.ofInt 0)

/-- `Iterator::sum` of integers, wrapping as Rust's unchecked build does. -/
def sumWrapping {α : Type} [Scalar α] (l : List α) : α := l.foldl (· + ·) (Scalar.ofInt 0)

/-- `min_by_key`'s step: the item and its key if its key is below the best so far. -/
def minStep {α κ : Type} [Ord κ] (f : α → M κ) (best : Option (κ × α)) (x : α) : M (Option (κ × α)) := do
  let k ← f x
  pure (match best with
    | some (b, _) => if compare k b == .lt then some (k, x) else best
    | none => some (k, x))

/-- `Iterator::min_by_key`: the first item of the least key. -/
def minByKey {α κ : Type} [Ord κ] (f : α → κ) (l : List α) : Option α :=
  (l.foldl (fun best x => match best with
    | some (b, _) => if compare (f x) b == .lt then some (f x, x) else best
    | none => some (f x, x)) none).map (·.2)

/-- `Iterator::min_by_key` where the key or an item may panic. -/
def lazyMinByKey {α κ : Type} [Ord κ] (f : α → M κ) (l : List (Lazy α)) : M (Option α) := do
  pure ((← lazyFold (minStep f) none l).map (·.2))

/-- A fold over an iterator written in a translated crate, calling its `next` until it returns
`none` and folding each item in before the next call, as Rust's `fold` does. -/
def drainFold {σ α β : Type} (next : σ → M (Option α × σ)) (f : β → α → M β) (b : β) (s : σ) : M β := do
  match ← next s with
  | (none, _) => pure b
  | (some x, s) => drainFold next f (← f b x) s
partial_fixpoint

/-- The items of an iterator written in a translated crate: what a consumer that reads each
item, such as `count`, runs. -/
def drain {σ α : Type} (next : σ → M (Option α × σ)) (s : σ) : M (List α) :=
  List.reverse <$> drainFold next (fun l x => pure (x :: l)) [] s

/-- `Iterator::min_by_key` over an iterator written in a translated crate, each key made as its
item arrives. -/
def drainMinByKey {σ α κ : Type} [Ord κ] (next : σ → M (Option α × σ)) (f : α → M κ) (s : σ) :
    M (Option α) := do
  pure ((← drainFold next (minStep f) none s).map (·.2))

/-- `Iterator::next`: the items after, and the first. -/
def listNext {α : Type} (l : List α) : List α × Option α :=
  match l with
  | [] => ([], none)
  | x :: r => (r, some x)

/-- `Iterator::next` on items that may panic: the first is made here, and the rest of its
run kept, made. -/
def listNextM {α : Type} : List (Lazy α) → M (List (Lazy α) × Option α)
  | [] => pure ([], none)
  | t :: r => do
    match ← t () with
    | [] => listNextM r
    | x :: xs => pure (lazy xs ++ r, some x)

/-- `Peekable::peek`: the items, all still there, and the first. -/
def listPeek {α : Type} (l : List α) : List α × Option α := (l, l.head?)

/-- `Peekable::peek` on items that may panic: the first is made here and kept. -/
def lazyPeek {α : Type} (l : List (Lazy α)) : M (List (Lazy α) × Option α) := do
  match ← listNextM l with
  | (r, some x) => pure (ready x :: r, some x)
  | (r, none) => pure (r, none)

/-- An iterator over an integer range wider than 16 bits, which Rust steps only as far as a
consumer reads: the items before the range still to make, the range as its start and how many
indices are left, what each index becomes, and the items after it. Every model steps it one item
at a time, so no list of the range's items is ever made. -/
structure Steps (α : Type) where
  front : List (Lazy α)
  lo : Int
  len : Nat
  make : Int → Lazy α
  back : List (Lazy α)

instance {α : Type} : Inhabited (Steps α) := ⟨⟨[], 0, 0, fun _ _ => pure [], []⟩⟩

namespace Steps

/-- An integer `Range`'s items, stepped on demand. -/
def ofRange {α : Type} [Scalar α] (r : α × α) : Steps α :=
  ⟨[], val r.1, (val r.2 - val r.1).toNat, fun i => ready (Scalar.ofInt i), []⟩

/-- An integer `RangeInclusive`'s items, stepped on demand, or none once exhausted. -/
def ofRangeInclusive {α : Type} [Scalar α] (r : α × α × Bool) : Steps α :=
  ⟨[], val r.1, if r.2.2 then 0 else (val r.2.1 + 1 - val r.1).toNat, fun i => ready (Scalar.ofInt i), []⟩

/-- How many items are left to step, each making none, one, or a run. -/
def size {α : Type} (s : Steps α) : Nat := s.front.length + s.len + s.back.length

/-- The next item still to make, and the steps after it, making nothing. -/
def uncons {α : Type} (s : Steps α) : Option (Lazy α × Steps α) :=
  match s.front, s.len, s.back with
  | t :: r, _, _ => some (t, { s with front := r })
  | [], n + 1, _ => some (s.make s.lo, { s with lo := s.lo + 1, len := n })
  | [], 0, t :: r => some (t, { s with back := r })
  | [], 0, [] => none

/-- `f` on each item still to make, in order, from `b`, until it breaks: at most `n` of them. -/
def tryFoldN {α β : Type} (f : β → Lazy α → M (ControlFlow β β)) : Nat → β → Steps α → M (ControlFlow β β)
  | 0, b, _ => pure (.Continue b)
  | n + 1, b, s =>
    match s.uncons with
    | none => pure (.Continue b)
    | some (t, r) => do
      match ← f b t with
      | .Continue b => tryFoldN f n b r
      | .Break b => pure (.Break b)

/-- `f` on each item still to make, in order, from `b`, until it breaks, each made only when
reached: `Iterator::try_fold`, which every consumer here is. -/
def tryFold {α β : Type} (f : β → Lazy α → M (ControlFlow β β)) (b : β) (s : Steps α) : M β := do
  match ← tryFoldN f s.size b s with
  | .Continue b | .Break b => pure b

/-- Each item's action `h` makes of it. -/
def lift {α β : Type} (h : Lazy α → Lazy β) (s : Steps α) : Steps β :=
  ⟨s.front.map h, s.lo, s.len, h ∘ s.make, s.back.map h⟩

/-- An adaptor over items still to make, as `Rust.lazyStep`. -/
def lazyStep {α β : Type} (f : α → M (List β)) : Steps α → Steps β :=
  lift fun t _ => do flatMapM f (← t ())

def lazyMap {α β : Type} (f : α → M β) : Steps α → Steps β := lazyStep fun a => do pure [← f a]

def lazyFilter {α : Type} (p : α → M Bool) : Steps α → Steps α :=
  lazyStep fun a => do pure (if ← p a then [a] else [])

def lazyFilterMap {α β : Type} (f : α → M (Option β)) : Steps α → Steps β :=
  lazyStep fun a => do pure (← f a).toList

def lazyFlatMap {α β γ : Type} (f : α → M β) (items : β → List γ) : Steps α → Steps γ :=
  lazyStep fun a => do pure (items (← f a))

/-- `Iterator::rev`: the items from the back, the range's from its last index, a run's too. -/
def lazyRev {α : Type} (s : Steps α) : Steps α :=
  let rev := fun (t : Lazy α) _ => List.reverse <$> t ()
  ⟨s.back.reverse.map rev, s.lo, s.len, fun i => rev (s.make (2 * s.lo + s.len - 1 - i)), s.front.reverse.map rev⟩

/-- `Iterator::chain` of these steps, then items. -/
def append {α : Type} (s : Steps α) (l : List (Lazy α)) : Steps α := { s with back := s.back ++ l }

/-- `Iterator::chain` of items, then these steps. -/
def prepend {α : Type} (l : List (Lazy α)) (s : Steps α) : Steps α := { s with front := l ++ s.front }

/-- A fold over every item, each made as the fold reaches it. -/
def lazyFold {α β : Type} (f : β → α → M β) (b : β) (s : Steps α) : M β :=
  tryFold (fun b t => do pure (.Continue (← (← t ()).foldlM f b))) b s

/-- Make every item, in order, as `collect` does. -/
def run {α : Type} (s : Steps α) : M (List α) :=
  List.reverse <$> lazyFold (fun l x => pure (x :: l)) [] s

def lazyAny {α : Type} (g : α → M Bool) (s : Steps α) : M Bool :=
  tryFold (fun _ t => do if ← (← t ()).anyM g then pure (.Break true) else pure (.Continue false)) false s

def lazyAll {α : Type} (g : α → M Bool) (s : Steps α) : M Bool :=
  tryFold (fun _ t => do if ← (← t ()).allM g then pure (.Continue true) else pure (.Break false)) true s

def lazyAnyState {α σ : Type} (f : σ → α → M (Bool × σ)) (s : σ) (it : Steps α) : M (Bool × σ) :=
  tryFold (fun p t => do
    let p ← anyStateM f p.2 (← t ())
    pure (if p.1 then .Break p else .Continue p)) (false, s) it

def lazyAllState {α σ : Type} (f : σ → α → M (Bool × σ)) (s : σ) (it : Steps α) : M (Bool × σ) :=
  tryFold (fun p t => do
    let p ← allStateM f p.2 (← t ())
    pure (if p.1 then .Continue p else .Break p)) (true, s) it

def lazyFind {α : Type} (g : α → M Bool) (s : Steps α) : M (Option α) :=
  tryFold (fun _ t => do
    match ← (← t ()).findM? g with
    | some x => pure (.Break (some x))
    | none => pure (.Continue none)) none s

def lazyFindMap {α β : Type} (f : α → M (Option β)) (s : Steps α) : M (Option β) :=
  tryFold (fun _ t => do
    match ← (← t ()).findSomeM? f with
    | some x => pure (.Break (some x))
    | none => pure (.Continue none)) none s

/-- `Iterator::position`: how many items came before the first that passes. -/
def lazyPosition {α : Type} (g : α → M Bool) (s : Steps α) : M (Option UInt64) := do
  let r ← tryFold (fun (p : Nat × Option UInt64) t => do
    let mut n := p.1
    for x in ← t () do
      if ← g x then return .Break (n, some n.toUInt64)
      n := n + 1
    pure (.Continue (n, none))) (0, none) s
  pure r.2

def lazyMinByKey {α κ : Type} [Ord κ] (f : α → M κ) (s : Steps α) : M (Option α) := do
  pure ((← lazyFold (minStep f) none s).map (·.2))

/-- `Iterator::next`: the first item, made here, the rest of its run kept, made; at most `n`
items are stepped past before it. -/
def nextN {α : Type} : Nat → Steps α → M (Steps α × Option α)
  | 0, s => pure (s, none)
  | n + 1, s =>
    match s.uncons with
    | none => pure (s, none)
    | some (t, r) => do
      match ← t () with
      | [] => nextN n r
      | x :: xs => pure ({ r with front := lazy xs ++ r.front }, some x)

def listNextM {α : Type} (s : Steps α) : M (Steps α × Option α) := nextN s.size s

/-- `Peekable::peek`: the first item is made here and kept. -/
def lazyPeek {α : Type} (s : Steps α) : M (Steps α × Option α) := do
  match ← listNextM s with
  | (r, some x) => pure ({ r with front := ready x :: r.front }, some x)
  | (r, none) => pure (r, none)

end Steps

/-- An iterator stepped by its `next` alone, as Rust steps it: its state, and the `next` that
makes the next item, if any, and the state after. A `scan`, and an adaptor over one or over an
iterator written in a translated crate, is one, so each item is made only when a consumer asks,
and a `scan` that stops ends the items there. -/
structure Iter (σ α : Type) where
  state : σ
  next : σ → M (Option α × σ)

instance {σ α : Type} [Inhabited σ] : Inhabited (Iter σ α) := ⟨⟨default, fun s => pure (none, s)⟩⟩

namespace Iter

/-- A list's items, as made ones. -/
def ofList {α : Type} (l : List α) : Iter (List α) α :=
  ⟨l, fun l => pure (match l with | [] => (none, []) | x :: r => (some x, r))⟩

/-- Items still to make, each made when stepped. -/
def ofLazy {α : Type} (l : List (Lazy α)) : Iter (List (Lazy α)) α :=
  ⟨l, fun l => do let (r, x) ← listNextM l; pure (x, r)⟩

/-- The next item of steps, made now, skipping items that make none, and the steps after:
one `uncons` per item, never counting what is left. -/
def stepNext {α : Type} (s : Steps α) : M (Option α × Steps α) := do
  match s.uncons with
  | none => pure (none, s)
  | some (t, r) =>
    match ← t () with
    | [] => stepNext r
    | x :: xs => pure (some x, { r with front := lazy xs ++ r.front })
partial_fixpoint

/-- A wide range's items, each made when stepped. -/
def ofSteps {α : Type} (s : Steps α) : Iter (Steps α) α := ⟨s, stepNext⟩

/-- `Iterator::map`. -/
def map {σ α β : Type} (f : α → M β) (it : Iter σ α) : Iter σ β :=
  ⟨it.state, fun s => do
    match ← it.next s with
    | (none, s) => pure (none, s)
    | (some a, s) => pure (some (← f a), s)⟩

/-- `Iterator::flat_map`, stepping its current inner iterator before making the next one. The
outer iterator is dropped at its first `none`, as Rust fuses it, so a `scan` that would yield
again is never stepped after it. -/
def flatMap {σ τ α β : Type} (f : α → M (Iter τ β)) (it : Iter σ α) :
    Iter (Option σ × Option (Iter τ β)) β :=
  ⟨(some it.state, none), step⟩
where
  step : (Option σ × Option (Iter τ β)) → M (Option β × (Option σ × Option (Iter τ β)))
    | (s, some inner) => do
      let (x, t) ← inner.next inner.state
      match x with
      | some x => pure (some x, (s, some { inner with state := t }))
      | none => step (s, none)
    | (none, none) => pure (none, (none, none))
    | (some s, none) => do
      match ← it.next s with
      | (none, _) => pure (none, (none, none))
      | (some x, s) => step (some s, some (← f x))
  partial_fixpoint

/-- `Iterator::next`, returning the iterator's updated state before the item. -/
def nextItem {σ α : Type} (it : Iter σ α) : M (Iter σ α × Option α) := do
  let (x, state) ← it.next it.state
  pure ({ it with state }, x)

/-- Fold in each item before requesting the next. -/
def fold {σ α β : Type} (f : β → α → M β) (b : β) (it : Iter σ α) : M β :=
  drainFold it.next f b it.state

/-- Collect all items in source order. -/
def items {σ α : Type} (it : Iter σ α) : M (List α) := drain it.next it.state

/-- `Iterator::min_by_key`, evaluating each key as its item arrives. -/
def minByKey {σ α κ : Type} [Ord κ] (f : α → M κ) (it : Iter σ α) : M (Option α) :=
  drainMinByKey it.next f it.state

/-- `Iterator::scan`: `f` takes the state and each item, returning what it yields, `none` to
stop, and the state it wrote. The source is stepped again on the next call, as Rust's is. -/
def scan {σ α β γ : Type} (st : β) (f : β → α → M (Option γ × β)) (it : Iter σ α) : Iter (σ × β) γ :=
  ⟨(it.state, st), fun (s, st) => do
    match ← it.next s with
    | (none, s) => pure (none, (s, st))
    | (some a, s) => do
      let (o, st) ← f st a
      pure (o, (s, st))⟩

/-- `Iterator::chain`: the first iterator's items until it returns `none`, after which it is
dropped, then the second's, which is stepped again on each call. -/
def chain {σ τ α : Type} (a : Iter σ α) (b : Iter τ α) : Iter (Option σ × τ) α :=
  ⟨(some a.state, b.state), fun (s, t) => do
    -- Stepped only once the first has ended, as Rust steps it.
    let rest := fun (_ : Unit) => do
      let (x, t) ← b.next t
      pure (x, ((none : Option σ), t))
    match s with
    | none => rest ()
    | some s =>
      match ← a.next s with
      | (some x, s) => pure (some x, (some s, t))
      | (none, _) => rest ()⟩

/-- `any` from state `s`, stepping until an item passes `g` or `next` returns `none`. -/
def anyFrom {σ α : Type} (next : σ → M (Option α × σ)) (g : α → M Bool) (s : σ) : M Bool := do
  match ← next s with
  | (none, _) => pure false
  | (some x, s) => if ← g x then pure true else anyFrom next g s
partial_fixpoint

/-- `Iterator::any`, making items only until one passes. -/
def any {σ α : Type} (g : α → M Bool) (it : Iter σ α) : M Bool := anyFrom it.next g it.state

end Iter

/-- A bound of a range, as `RangeBounds` gives it. -/
inductive Bound (κ : Type) where
  | included (k : κ)
  | excluded (k : κ)
  | unbounded
deriving Repr, DecidableEq, Inhabited

namespace Bound

/-- A `Range`'s bounds. -/
def range {κ : Type} (r : κ × κ) : Bound κ × Bound κ := (.included r.1, .excluded r.2)

/-- A `RangeInclusive`'s bounds: once a caller stepped it past its last item, its start
excluded, so it holds nothing, as Rust's. -/
def rangeInclusive {κ : Type} (r : κ × κ × Bool) : Bound κ × Bound κ :=
  (.included r.1, if r.2.2 then .excluded r.1 else .included r.2.1)

/-- Whether `k` lies above `lo`. -/
def above {κ : Type} [Ord κ] (lo : Bound κ) (k : κ) : Bool :=
  match lo with
  | .included b => compare k b != .lt
  | .excluded b => compare k b == .gt
  | .unbounded => true

/-- Whether `k` lies below `hi`. -/
def below {κ : Type} [Ord κ] (hi : Bound κ) (k : κ) : Bool :=
  match hi with
  | .included b => compare k b != .gt
  | .excluded b => compare k b == .lt
  | .unbounded => true

/-- `range`'s panic on bounds out of order, which names the collection `what`. -/
def check {κ : Type} [Ord κ] (what : String) : Bound κ × Bound κ → M Unit
  | (.excluded s, .excluded e) =>
    if compare s e == .eq then throw s!"range start and end are equal and excluded in {what}"
    else if compare s e == .gt then throw s!"range start is greater than range end in {what}"
    else pure ()
  | (.included s, .included e) | (.included s, .excluded e) | (.excluded s, .included e) =>
    if compare s e == .gt then throw s!"range start is greater than range end in {what}" else pure ()
  | _ => pure ()

end Bound

/-- `BTreeMap`: its entries in ascending key order, each key once, and whether it has ever
held one, which std's root records: `range` panics on bounds out of order only then. Its `==`
and order skip the flag, as Rust's do, so it has no `DecidableEq`: Lean's `=` tells an
emptied map from a fresh one. -/
structure BTreeMap (κ ν : Type) where
  entries : List (κ × ν)
  held : Bool
deriving Repr

namespace BTreeMap

/-- `BTreeMap::new`, which holds no root. -/
def empty {κ ν : Type} : BTreeMap κ ν := ⟨[], false⟩

instance {κ ν : Type} : Inhabited (BTreeMap κ ν) := ⟨empty⟩

instance {κ ν : Type} [BEq κ] [BEq ν] : BEq (BTreeMap κ ν) := ⟨fun a b => a.entries == b.entries⟩

/-- Lexicographic over the entries, as Rust's. -/
instance {κ ν : Type} [Ord κ] [Ord ν] : Ord (BTreeMap κ ν) :=
  ⟨fun a b => List.compareLex compare a.entries b.entries⟩

/-- `BTreeMap::get`. -/
def get {κ ν : Type} [Ord κ] (m : BTreeMap κ ν) (k : κ) : Option ν :=
  (m.entries.find? fun e => compare e.1 k == .eq).map (·.2)

/-- `BTreeMap::contains_key`. -/
def containsKey {κ ν : Type} [Ord κ] (m : BTreeMap κ ν) (k : κ) : Bool :=
  m.entries.any fun e => compare e.1 k == .eq

/-- `BTreeMap::len`. -/
def len {κ ν : Type} (m : BTreeMap κ ν) : UInt64 :=
  m.entries.length.toUInt64

/-- `BTreeMap::keys`. -/
def keys {κ ν : Type} (m : BTreeMap κ ν) : List κ := m.entries.map (·.1)

/-- Map membership checks the ordering of the keys. -/
@[spec] theorem containsKey_spec {κ ν : Type} [Ord κ] (m : BTreeMap κ ν) (k : κ) :
    m.containsKey k = m.keys.any (fun key => compare key k == .eq) := by
  simp only [containsKey, keys, List.any_map, Function.comp_def]

/-- Extending the keys of a map preserves successful membership tests. -/
theorem containsKey_mono {κ ν : Type} [Ord κ] {m n : BTreeMap κ ν}
    (h : m.keys ⊆ n.keys) {k : κ} (hk : m.containsKey k) : n.containsKey k := by
  simp only [containsKey_spec, List.any_eq_true] at hk ⊢
  obtain ⟨key, hkey, heq⟩ := hk
  exact ⟨key, h hkey, heq⟩

/-- `BTreeMap::values`. -/
def values {κ ν : Type} (m : BTreeMap κ ν) : List ν := m.entries.map (·.2)

/-- `BTreeMap::is_empty`. -/
def isEmpty {κ ν : Type} (m : BTreeMap κ ν) : Bool := m.entries.isEmpty

/-- `BTreeMap::get_key_value`. -/
def getKeyValue {κ ν : Type} [Ord κ] (m : BTreeMap κ ν) (k : κ) : Option (κ × ν) :=
  m.entries.find? fun e => compare e.1 k == .eq

/-- `get` by a borrowed form of the key, which `f` lends, as `Borrow` does. -/
def getBy {κ ρ ν : Type} [Ord ρ] (f : κ → ρ) (m : BTreeMap κ ν) (q : ρ) : Option ν :=
  (m.entries.find? fun e => compare (f e.1) q == .eq).map (·.2)

/-- `get_key_value` by a borrowed form of the key. -/
def getKeyValueBy {κ ρ ν : Type} [Ord ρ] (f : κ → ρ) (m : BTreeMap κ ν) (q : ρ) : Option (κ × ν) :=
  m.entries.find? fun e => compare (f e.1) q == .eq

/-- `contains_key` by a borrowed form of the key. -/
def containsKeyBy {κ ρ ν : Type} [Ord ρ] (f : κ → ρ) (m : BTreeMap κ ν) (q : ρ) : Bool :=
  m.entries.any fun e => compare (f e.1) q == .eq

/-- `map[&k]`, panicking as Rust's does when `k` is absent. -/
def index {κ ν : Type} [Ord κ] (m : BTreeMap κ ν) (k : κ) : M ν :=
  expect (m.get k) "no entry found for key"

/-- `map[q]` by a borrowed form of the key, which `f` lends. -/
def indexBy {κ ρ ν : Type} [Ord ρ] (f : κ → ρ) (m : BTreeMap κ ν) (q : ρ) : M ν :=
  expect (m.getBy f q) "no entry found for key"

/-- Insert into ascending entries: the entries, and the value `k` had. Rust keeps the key
it had, which a structural key cannot tell apart. -/
def insertIn {κ ν : Type} [Ord κ] (k : κ) (v : ν) : List (κ × ν) → List (κ × ν) × Option ν
  | [] => ([(k, v)], none)
  | e :: rest =>
    match compare k e.1 with
    | .lt => ((k, v) :: e :: rest, none)
    | .eq => ((e.1, v) :: rest, some e.2)
    | .gt => let r := insertIn k v rest; (e :: r.1, r.2)

/-- `BTreeMap::insert`: the map, and the value `k` had. -/
def insert {κ ν : Type} [Ord κ] (m : BTreeMap κ ν) (k : κ) (v : ν) : BTreeMap κ ν × Option ν :=
  let r := insertIn k v m.entries
  (⟨r.1, true⟩, r.2)

/-- `BTreeMap::remove`: the map, and the value `k` had. An emptied map keeps its root. -/
def remove {κ ν : Type} [Ord κ] (m : BTreeMap κ ν) (k : κ) : BTreeMap κ ν × Option ν :=
  ({ m with entries := m.entries.filter fun e => compare e.1 k != .eq }, m.get k)

/-- `BTreeMap::remove` by a borrowed form of the key, which `f` lends. -/
def removeBy {κ ρ ν : Type} [Ord ρ] (f : κ → ρ) (m : BTreeMap κ ν) (q : ρ) : BTreeMap κ ν × Option ν :=
  ({ m with entries := m.entries.filter fun e => compare (f e.1) q != .eq }, m.getBy f q)

/-- The value at `k`, which a `&mut` from `get_mut` or `entry` reads. Such a lens exists only
while `k` is in the map, so `default` is never the answer. -/
def valueAt {κ ν : Type} [Ord κ] [Inhabited ν] (m : BTreeMap κ ν) (k : κ) : ν :=
  (m.get k).getD default

/-- Write `v` at `k`, as a `&mut` from `get_mut` or `entry` does. -/
def setAt {κ ν : Type} [Ord κ] (m : BTreeMap κ ν) (k : κ) (v : ν) : BTreeMap κ ν :=
  (m.insert k v).1

/-- `valueAt` by a borrowed form of the key, which a `&mut` from `get_mut` by it reads. -/
def valueAtBy {κ ρ ν : Type} [Ord ρ] [Inhabited ν] (f : κ → ρ) (m : BTreeMap κ ν) (q : ρ) : ν :=
  (m.getBy f q).getD default

/-- Write `v` at the key whose borrowed form is `q`, which the map holds while a `&mut` from
`get_mut` by it lives. -/
def setAtBy {κ ρ ν : Type} [Ord ρ] (f : κ → ρ) (m : BTreeMap κ ν) (q : ρ) (v : ν) : BTreeMap κ ν :=
  { m with entries := m.entries.map fun e => if compare (f e.1) q == .eq then (e.1, v) else e }

/-- `entry(k).or_insert_with(f)`, `or_insert`, and `or_default`: the map, holding `f ()` at
`k` if it held nothing there. -/
def orInsertWith {κ ν : Type} [Ord κ] (m : BTreeMap κ ν) (k : κ) (f : Unit → ν) : BTreeMap κ ν :=
  if m.containsKey k then m else m.setAt k (f ())

/-- `orInsertWith` with an `f` that may panic, run only if `k` is absent. -/
def orInsertWithM {κ ν : Type} [Ord κ] (m : BTreeMap κ ν) (k : κ) (f : Unit → M ν) : M (BTreeMap κ ν) :=
  if m.containsKey k then pure m else m.setAt k <$> f ()

/-- `BTreeMap::retain`, whose `f` returns whether to keep an entry and the value it wrote there,
called on each entry in ascending order. -/
def retain {κ ν : Type} (m : BTreeMap κ ν) (f : κ → ν → Bool × ν) : BTreeMap κ ν :=
  { m with entries := m.entries.filterMap fun e => let r := f e.1 e.2; if r.1 then some (e.1, r.2) else none }

/-- `retain` with an `f` that may panic. -/
def retainM {κ ν : Type} (m : BTreeMap κ ν) (f : κ → ν → M (Bool × ν)) : M (BTreeMap κ ν) := do
  let entries ← m.entries.filterMapM fun e => do
    let r ← f e.1 e.2
    pure (if r.1 then some (e.1, r.2) else none)
  pure { m with entries }

/-- `BTreeMap::pop_first`: the map, and its first entry. -/
def popFirst {κ ν : Type} (m : BTreeMap κ ν) : BTreeMap κ ν × Option (κ × ν) :=
  ({ m with entries := m.entries.drop 1 }, m.entries.head?)

/-- `BTreeMap::clone` of a map whose keys and values clone by copy: an empty one clones to a
fresh map, as Rust's does. -/
def clone {κ ν : Type} (m : BTreeMap κ ν) : BTreeMap κ ν := if m.entries.isEmpty then empty else m

/-- `BTreeMap::clone` of a map whose keys clone by copy, cloning the values in tree order: an
empty one clones to a fresh map, as `clone`. -/
def cloneValues {κ ν : Type} (value : ν → M ν) (m : BTreeMap κ ν) : M (BTreeMap κ ν) := do
  let entries ← m.entries.mapM fun (k, v) => do pure (k, ← value v)
  pure (clone { m with entries })

/-- `BTreeMap::range`: the entries within `r`, after its panic on bounds out of order, which
only a map that has held an entry checks. -/
def range {κ ν : Type} [Ord κ] (m : BTreeMap κ ν) (r : Bound κ × Bound κ) : M (List (κ × ν)) := do
  if m.held then Bound.check "BTreeMap" r
  pure (m.entries.filter fun e => r.1.above e.1 && r.2.below e.1)

/-- `range` by bounds on a borrowed form of the key, which `f` lends. -/
def rangeBy {κ ρ ν : Type} [Ord ρ] (f : κ → ρ) (m : BTreeMap κ ν) (r : Bound ρ × Bound ρ) : M (List (κ × ν)) := do
  if m.held then Bound.check "BTreeMap" r
  pure (m.entries.filter fun e => r.1.above (f e.1) && r.2.below (f e.1))

end BTreeMap

/-- `BTreeSet`: its items in ascending order, each once, and whether it has ever held one, as
`BTreeMap`'s flag. -/
structure BTreeSet (κ : Type) where
  items : List κ
  held : Bool
deriving Repr

namespace BTreeSet

/-- `BTreeSet::new`, which holds no root. -/
def empty {κ : Type} : BTreeSet κ := ⟨[], false⟩

instance {κ : Type} : Inhabited (BTreeSet κ) := ⟨empty⟩

instance {κ : Type} [BEq κ] : BEq (BTreeSet κ) := ⟨fun a b => a.items == b.items⟩

/-- Lexicographic over the items, as Rust's. -/
instance {κ : Type} [Ord κ] : Ord (BTreeSet κ) := ⟨fun a b => List.compareLex compare a.items b.items⟩

/-- `BTreeSet::contains`. -/
def contains {κ : Type} [Ord κ] (s : BTreeSet κ) (k : κ) : Bool :=
  s.items.any fun x => compare x k == .eq

/-- `BTreeSet::get`: the item equal to `k`. -/
def get {κ : Type} [Ord κ] (s : BTreeSet κ) (k : κ) : Option κ :=
  s.items.find? fun x => compare x k == .eq

/-- `contains` by a borrowed form of the item, which `f` lends, as `Borrow` does. -/
def containsBy {κ ρ : Type} [Ord ρ] (f : κ → ρ) (s : BTreeSet κ) (q : ρ) : Bool :=
  s.items.any fun x => compare (f x) q == .eq

/-- `get` by a borrowed form of the item. -/
def getBy {κ ρ : Type} [Ord ρ] (f : κ → ρ) (s : BTreeSet κ) (q : ρ) : Option κ :=
  s.items.find? fun x => compare (f x) q == .eq

/-- `BTreeSet::len`. -/
def len {κ : Type} (s : BTreeSet κ) : UInt64 :=
  s.items.length.toUInt64

/-- Insert into ascending items, unless one equal to `k` is there already. -/
def insertIn {κ : Type} [Ord κ] (k : κ) : List κ → List κ
  | [] => [k]
  | x :: rest =>
    match compare k x with
    | .lt => k :: x :: rest
    | .eq => x :: rest
    | .gt => x :: insertIn k rest

/-- `BTreeSet::insert`: the set, and whether `k` was new to it. -/
def insert {κ : Type} [Ord κ] (s : BTreeSet κ) (k : κ) : BTreeSet κ × Bool :=
  (⟨insertIn k s.items, true⟩, !s.contains k)

/-- `BTreeSet::remove`: the set, and whether `k` was in it. An emptied set keeps its root. -/
def remove {κ : Type} [Ord κ] (s : BTreeSet κ) (k : κ) : BTreeSet κ × Bool :=
  ({ s with items := s.items.filter fun x => compare x k != .eq }, s.contains k)

/-- `BTreeSet::remove` by a borrowed form of the item, which `f` lends. -/
def removeBy {κ ρ : Type} [Ord ρ] (f : κ → ρ) (s : BTreeSet κ) (q : ρ) : BTreeSet κ × Bool :=
  ({ s with items := s.items.filter fun x => compare (f x) q != .eq }, s.containsBy f q)

/-- `BTreeSet::pop_first`: the set, and its first item. -/
def popFirst {κ : Type} (s : BTreeSet κ) : BTreeSet κ × Option κ :=
  ({ s with items := s.items.drop 1 }, s.items.head?)

/-- `BTreeSet::extend`: each item inserted in turn. -/
def extend {κ : Type} [Ord κ] (s : BTreeSet κ) (l : List κ) : BTreeSet κ :=
  l.foldl (fun s k => (s.insert k).1) s

/-- `collect` into a `BTreeSet`, and `BTreeSet::from` an array: a fresh set when there are no
items, as Rust's, keeping the last of equal items where `extend` keeps the first. -/
def ofList {κ : Type} [Ord κ] (l : List κ) : BTreeSet κ := empty.extend l.reverse

/-- `BTreeSet::clone` of a set whose items clone by copy, as `BTreeMap.clone`. -/
def clone {κ : Type} (s : BTreeSet κ) : BTreeSet κ := if s.items.isEmpty then empty else s

/-- `BTreeSet::range`, as `BTreeMap.range`. -/
def range {κ : Type} [Ord κ] (s : BTreeSet κ) (r : Bound κ × Bound κ) : M (List κ) := do
  if s.held then Bound.check "BTreeSet" r
  pure (s.items.filter fun k => r.1.above k && r.2.below k)

/-- `range` by bounds on a borrowed form of the item, as `BTreeMap.rangeBy`. -/
def rangeBy {κ ρ : Type} [Ord ρ] (f : κ → ρ) (s : BTreeSet κ) (r : Bound ρ × Bound ρ) : M (List κ) := do
  if s.held then Bound.check "BTreeSet" r
  pure (s.items.filter fun k => r.1.above (f k) && r.2.below (f k))

end BTreeSet

unsigned_scalar UInt8 8
unsigned_scalar UInt16 16
unsigned_scalar UInt32 32
unsigned_scalar UInt64 64
signed_scalar Int8 8
signed_scalar Int16 16
signed_scalar Int32 32
signed_scalar Int64 64

instance : Scalar UInt128 where
  val x := (x.toNat : Int)
  lo := 0
  hi := 2 ^ 128 - 1
  ofInt i := UInt128.ofNat (i % 2 ^ 128).toNat
  val_add a b _ h := by
    show ((a.toBitVec + b.toBitVec).toNat : Int) = _
    simp only [BitVec.toNat_add, UInt128.toNat] at *
    rw [Nat.mod_eq_of_lt (by omega)]; push_cast; rfl
  val_sub a b l _ := by
    show ((a.toBitVec - b.toBitVec).toNat : Int) = _
    simp only [UInt128.toNat] at *
    have hle : b.toBitVec ≤ a.toBitVec := by rw [BitVec.le_def]; omega
    rw [BitVec.toNat_sub_of_le hle]; omega
  val_mul a b _ h := by
    show ((a.toBitVec * b.toBitVec).toNat : Int) = _
    simp only [BitVec.toNat_mul, UInt128.toNat] at *
    have : (a.toBitVec.toNat * b.toBitVec.toNat : Int) = ((a.toBitVec.toNat * b.toBitVec.toNat : Nat) : Int) := by push_cast; rfl
    rw [Nat.mod_eq_of_lt (by omega)]; omega

instance : Scalar Int128 where
  val x := x.toInt
  lo := -2 ^ 127
  hi := 2 ^ 127 - 1
  ofInt i := Int128.ofInt i
  val_add a b l h := by
    show (a.toBitVec + b.toBitVec).toInt = _
    simp only [Int128.toInt] at *
    rw [BitVec.toInt_add, Int.bmod_eq_of_le] <;> omega
  val_sub a b l h := by
    show (a.toBitVec - b.toBitVec).toInt = _
    simp only [Int128.toInt] at *
    rw [BitVec.toInt_sub, Int.bmod_eq_of_le] <;> omega
  val_mul a b l h := by
    show (a.toBitVec * b.toBitVec).toInt = _
    simp only [Int128.toInt] at *
    rw [BitVec.toInt_mul, Int.bmod_eq_of_le] <;> omega

/-- Closes a goal that follows from its hypotheses by linear arithmetic on the values of
unsigned integers up to `UInt64` (not `UInt128`), after unfolding `@[simp]` definitions, a range check's bounds, a panic's
postcondition, and membership in a pushed `Array`. -/
macro "rust_arith" : tactic => `(tactic| (
  simp_all +zetaDelta [Scalar.val, Scalar.lo, Scalar.hi, ExceptConds.false, Array.mem_push,
    or_imp, and_imp, forall_and, forall_eq, forall_eq', Prod.ext_iff,
    UInt8.le_iff_toNat_le, UInt8.lt_iff_toNat_lt, UInt8.toNat_add, UInt8.toNat_sub,
    UInt8.toNat_mul, UInt8.toNat_toUInt16, UInt8.toNat_toUInt32, UInt8.toNat_toUInt64,
    UInt16.le_iff_toNat_le, UInt16.lt_iff_toNat_lt, UInt16.toNat_add, UInt16.toNat_sub,
    UInt16.toNat_mul, UInt16.toNat_toUInt32, UInt16.toNat_toUInt64,
    UInt32.le_iff_toNat_le, UInt32.lt_iff_toNat_lt, UInt32.toNat_add, UInt32.toNat_sub,
    UInt32.toNat_mul, UInt32.toNat_toUInt64,
    UInt64.le_iff_toNat_le, UInt64.lt_iff_toNat_lt, UInt64.toNat_add, UInt64.toNat_sub,
    UInt64.toNat_mul] <;>
  -- As a `BitVec`'s, so `omega` knows each value's bound.
  simp only [← UInt8.toNat_toBitVec, ← UInt16.toNat_toBitVec, ← UInt32.toNat_toBitVec,
    ← UInt64.toNat_toBitVec] at * <;>
  omega))

/-- Proves a triple on a function by stepping through its `Rust.M` binds, `if`s, and
`match`es, as Aeneas's `step*` does: unfolds the definitions it is given, takes each call's
`@[spec]` triple or one it is given (a loop's own theorem, for its recursive call), and closes
what each step leaves with `rust_arith`, returning the goals it cannot. -/
syntax "rust_spec" (" [" withoutPosition((Lean.Parser.Tactic.simpStar <|>
  Lean.Parser.Tactic.simpErase <|> Lean.Parser.Tactic.simpLemma),*,?) "]")? : tactic

-- `mvcgen` is deprecated for `Std.WP`'s experimental `vcgen`, which loses a recursive call's
-- arguments, so a loop's `decreasing_by` cannot see them. Switch to `vcgen` once it keeps
-- them. `mvcgen`'s `trivial` pass fails on a range check `rust_arith` closes, so it is off.
macro_rules
  | `(tactic| rust_spec $[[$args,*]]?) => do
    let args := args.getD {}
    `(tactic| ((
      set_option linter.deprecated.syntax false in
      set_option mvcgen.warning false in
      mvcgen -trivial [$args,*]) <;> try rust_arith))

end Rust

deriving instance DecidableEq for Except
-- `==` on a `Result` holding a map, which has no `DecidableEq`.
deriving instance BEq for Except
