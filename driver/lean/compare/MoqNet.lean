-- Translated from the `moq_net` crate by rust2-lean, with overflow checks on.
import Rust
import MoqPattern

set_option linter.unusedVariables false
-- Rust's wide tuples need deeper instance searches than Lean's default.
set_option synthInstance.maxSize 1024

namespace moq_net

/-- `path::Repr` -/
inductive path.Repr' where
  | Inline (len : UInt8) (buf : (Vector UInt8 22))
  | Static (x0 : String)
  | Shared (start : UInt16) (buf : String)
deriving Repr, DecidableEq, Inhabited

/-- `path::Path` -/
structure path.Path where
  x0 : path.Repr'
deriving Repr, Inhabited

/-- `route::prefix::Descendants` -/
structure route.«prefix».Descendants where
  lo : String
  hi : (Option String)
  root : Bool
deriving Repr, DecidableEq, Inhabited

/-- `route::relay::NodeId` -/
structure route.relay.NodeId where
  relay : UInt64
  marked : Bool
deriving Repr, DecidableEq, Inhabited, Ord

/-- `route::relay::Hop` -/
structure route.relay.Hop where
  node : route.relay.NodeId
  session : UInt64
deriving Repr, DecidableEq, Inhabited, Ord

/-- `route::relay::Offer` -/
structure route.relay.Offer where
  path : (Array route.relay.Hop)
  draining : Bool
  priority : Int8
  cost : UInt64
  marked : Bool
deriving Repr, DecidableEq, Inhabited

/-- `route::relay::Here` -/
structure route.relay.Here where
  closed : (Rust.BTreeMap (UInt64 × UInt64) UInt64)
  dead : (Rust.BTreeMap route.relay.Hop route.relay.NodeId)
  draining : (Rust.BTreeSet route.relay.NodeId)
deriving Repr, BEq, Inhabited

/-- `route::relay::Role` -/
inductive route.relay.Role where
  | Routing (x0 : route.relay.NodeId)
  | Scoped (x0 : (Array path.Path))
  | Endpoint
deriving Repr, Inhabited

/-- `route::relay::Port` -/
structure route.relay.Port where
  cost : UInt64
  priority : Int8
  upstream : Bool
  role : route.relay.Role
deriving Repr, Inhabited

/-- `route::relay::Best` -/
structure route.relay.Best (N : Type) where
  via : N
  offer : route.relay.Offer
deriving Repr, DecidableEq, BEq, Inhabited

/-- `route::relay::Claim` -/
structure route.relay.Claim (A : Type) where
  item : A
  cost : UInt64
  priority : Int8
  draining : Bool
  unavailable : Bool
  chain : (Array UInt64)
  marked : Bool
deriving Repr, DecidableEq, BEq, Inhabited

/-- `route::Item` -/
class route.Item (Self : Type) where
  lowered : Self → UInt64 → Rust.M Self
  above : Self → Rust.M UInt64
  epoch : Self → Rust.M UInt64

def path.Path.as_str (self : path.Path) : Rust.M String := do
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
  | .Shared t3_02 buf1 =>
    let start := t3_02
    let t21 := buf1
    let t19 := (← Rust.strSliceFrom t21 (start.toUInt64))
    let t18 := t19
    t2 := t18
  return t2

def path.Repr'.copy_bounded (s : String) : Rust.M path.Repr' := do
  if true then
    if ¬((Rust.strLen s) ≤ 4096) then
      throw "assertion failed: s.len() <= Path::MAX_BYTES"
  if (Rust.strLen s) ≤ 22 then
    let mut buf := Vector.replicate 22 (0 : UInt8)
    let range := (← Rust.slice buf.toArray (0 : UInt64) (Rust.strLen s))
    let t21 := Rust.asBytes s
    buf := Rust.setRange buf (0 : UInt64) (← Rust.copyFromSlice (Rust.rangeAt buf (0 : UInt64) (Rust.strLen s)) t21)
    return (path.Repr'.Inline ((Rust.strLen s).toUInt8) buf : path.Repr')
  else
    return (path.Repr'.Shared (0 : UInt16) s : path.Repr')

def path.Path.slice_from (self : path.Path) (n : UInt64) : Rust.M path.Path := do
  let t6 := (← self.as_str)
  let t4 := (← Rust.strSliceFrom t6 n)
  let rest := t4
  let t10 := self.x0
  match t10 with
  | .Static s =>
    let t39 := s
    let t18 := (← Rust.strSliceFrom t39 n)
    let t17 := t18
    return ({ x0 := (path.Repr'.Static t17 : path.Repr') } : path.Path)
  | .Shared t10_01 t10_1 =>
    let buf := t10_1
    let start := t10_01
    if (Rust.strLen rest) > 22 then
      let t33 := start
      let t34 := n.toUInt16
      return ({ x0 := (path.Repr'.Shared (← t33 +? t34) buf : path.Repr') } : path.Path)
    else
      return ({ x0 := (← path.Repr'.copy_bounded rest) } : path.Path)
  | .Inline t10_02 t10_11 =>
    return ({ x0 := (← path.Repr'.copy_bounded rest) } : path.Path)

def path.Path.prefix_len (self : path.Path) («prefix» : path.Path) : Rust.M (Option UInt64) := do
  let prefix1 := (← «prefix».as_str)
  if prefix1.isEmpty then
    return (some (0 : UInt64) : (Option UInt64))
  else
    let s := (← self.as_str)
    if prefix1.isPrefixOf s then
      if (Rust.strLen s) = (Rust.strLen prefix1) then
        return (some (Rust.strLen s) : (Option UInt64))
      else
        let t29 := Rust.asBytes s
        let t42 := (some (47 : UInt8) : (Option UInt8))
        let t39 := Rust.strLen prefix1
        return (if decide ((t29[(Rust.strLen prefix1).toNat]?) = t42) then some · else none) (← t39 +? 1)
    else
      return (none : (Option UInt64))

def path.Path.has_prefix (self : path.Path) («prefix» : path.Path) : Rust.M Bool := do
  return (← self.prefix_len «prefix»).isSome

def path.Path.PartialEq.eq (self : path.Path) (other : path.Path) : Rust.M Bool := do
  let t3 := (← self.as_str)
  return decide (t3 = (← other.as_str))

def path.Path.Ord.cmp (self : path.Path) (other : path.Path) : Rust.M Ordering := do
  let t4 := (← self.as_str)
  let t7 := (← other.as_str)
  return compare t4 t7

/-- `path::Path`'s hand-written comparisons, which Lean's instances call -/
instance : BEq path.Path := ⟨fun a b => Rust.compared (path.Path.PartialEq.eq a b)⟩
instance : Ord path.Path := ⟨fun a b => Rust.compared (path.Path.Ord.cmp a b)⟩

def path.Path.strip_prefix (self : path.Path) («prefix» : path.Path) : Rust.M (Option path.Path) := do
  let t4 := Rust.branch (← self.prefix_len «prefix»)
  match t4 with
  | .Continue val =>
    let n := val
    return (some (← self.slice_from n) : (Option path.Path))
  | .Break t4_01 =>
    return (none : (Option path.Path))

def path.Path.parts (self : path.Path) : Rust.M _root_.moq_pattern.parts.Parts := do
  let t3 := (← self.as_str)
  return _root_.moq_pattern.parts.parts t3

def path.Path.head_len_loop (parts : _root_.moq_pattern.parts.Parts) («end» : UInt64) (iter : (UInt64 × UInt64)) : Rust.M (Option UInt64) := do
  let mut parts := parts
  let mut «end» := «end»
  let mut iter := iter
  let r := Rust.rangeNext iter
  iter := r.1
  let t13 := r.2
  match id t13 with
  | none =>
    return (some «end» : (Option UInt64))
  | some t13_0 =>
    let i := t13_0
    let r1 ← _root_.moq_pattern.parts.Parts.Iterator.next parts
    let t24 := r1.1
    parts := r1.2
    let t23 := Rust.branch t24
    match id t23 with
    | .Continue val =>
      let t20 := Rust.strLen val
      let t31 := if decide (i > 0) then (1 : UInt64) else 0
      let t19 := (← t20 +? t31)
      «end» := (← «end» +? t19)
      return (← path.Path.head_len_loop parts «end» iter)
    | .Break t23_01 =>
      return (none : (Option UInt64))
partial_fixpoint

def path.Path.head_len (self : path.Path) (n : UInt64) : Rust.M (Option UInt64) := do
  let parts := (← self.parts)
  let «end» : UInt64 := 0
  let iter := ((0 : UInt64), n)
  let r2 ← path.Path.head_len_loop parts «end» iter
  return r2

def path.Path.head (self : path.Path) (n : UInt64) : Rust.M (Option path.Path) := do
  let t4 := Rust.branch (← self.head_len n)
  match t4 with
  | .Continue val =>
    let «end» := val
    let s := (← self.as_str)
    let t16 := self.x0
    let mut t15 : path.Path := default
    match t16 with
    | .Static s1 =>
      let t33 := s1
      let t22 := (← Rust.strSliceTo t33 «end»)
      let t21 := t22
      t15 := ({ x0 := (path.Repr'.Static t21 : path.Repr') } : path.Path)
    | _ =>
      let t29 := (← Rust.strSliceTo s «end»)
      let t28 := t29
      t15 := ({ x0 := (← path.Repr'.copy_bounded t28) } : path.Path)
    return (some t15 : (Option path.Path))
  | .Break t4_01 =>
    return (none : (Option path.Path))

def path.Path.is_empty (self : path.Path) : Rust.M Bool := do
  let t3 := (← self.as_str)
  return t3.isEmpty

def path.Path.Display.fmt (self : path.Path) (f : String) : Rust.M ((Except Unit Unit) × String) := do
  let mut f := f
  let args := ((← self.as_str))
  let t16 := args
  let args1 := #v[(Rust.Fmt.str t16)]
  let t15 := args1
  let r ← (Rust.Fmt.new [.arg] t15.toList) f
  let ret := r.1
  f := r.2
  return (ret, f)

def route.«prefix».Descendants.new.closure0 (arg1 : path.Path) : Rust.M String := do
  let t13 := arg1
  let args := (t13)
  let t14 := args
  let args1 := #v[(path.Path.Display.fmt t14)]
  let t12 := args1
  return (← Rust.format (Rust.Fmt.new [.arg, .lit "0"] t12.toList))

def route.«prefix».Descendants.new («prefix» : path.Path) : Rust.M route.«prefix».Descendants := do
  let d := (← «prefix».is_empty)
  let mut t2 : String := default
  if d then
    t2 := ""
  else
    let args := («prefix»)
    let t24 := args
    let args1 := #v[(path.Path.Display.fmt t24)]
    let t15 := args1
    t2 := (← Rust.format (Rust.Fmt.new [.arg, .lit "/"] t15.toList))
  let t16 := (← Rust.thenM (!(← «prefix».is_empty)) (fun _ => (route.«prefix».Descendants.new.closure0 «prefix»)))
  return ({ lo := t2, hi := t16, root := (← «prefix».is_empty) } : route.«prefix».Descendants)

def path.Path.Borrow.borrow (self : path.Path) : Rust.M String := do
  let t2 := (← self.as_str)
  return t2

def route.«prefix».Descendants.RangeBounds.start_bound (self : route.«prefix».Descendants) : (Rust.Bound String) := Id.run do
  if self.root then
    let t6 := self.lo
    let t4 := t6
    return (Rust.Bound.excluded t4 : (Rust.Bound String))
  else
    let t10 := self.lo
    let t8 := t10
    return (Rust.Bound.included t8 : (Rust.Bound String))

def route.«prefix».Descendants.RangeBounds.end_bound (self : route.«prefix».Descendants) : (Rust.Bound String) :=
  self.hi.elim (Rust.Bound.unbounded : (Rust.Bound String)) Rust.Bound.excluded

def route.prefix.below {V : Type} [Inhabited V] (map : (Rust.BTreeMap path.Path V)) («prefix» : path.Path) : Rust.M (List (path.Path × V)) := do
  let range := (← route.«prefix».Descendants.new «prefix»)
  return (← Rust.BTreeMap.rangeBy (fun k => Rust.compared (path.Path.Borrow.borrow k)) map (route.«prefix».Descendants.RangeBounds.start_bound range, route.«prefix».Descendants.RangeBounds.end_bound range))

def route.prefix.within_set (set : (Rust.BTreeSet path.Path)) («prefix» : path.Path) : Rust.M (List path.Path) := do
  let range := (← route.«prefix».Descendants.new «prefix»)
  return ((set.get «prefix»).toList) ++ (← Rust.BTreeSet.rangeBy (fun k => Rust.compared (path.Path.Borrow.borrow k)) set (route.«prefix».Descendants.RangeBounds.start_bound range, route.«prefix».Descendants.RangeBounds.end_bound range))

def route.relay.Offer.rank (self : route.relay.Offer) : (Bool × (Rust.Reverse Int8) × UInt64) :=
  (self.draining, ({ x0 := self.priority } : (Rust.Reverse Int8)), self.cost)

def route.relay.Offer.own (me : route.relay.NodeId) (origin : route.relay.NodeId) (upstream : Bool) : (Option route.relay.Offer) := Id.run do
  let hop := ({ node := me, session := (0 : UInt64) } : route.relay.Hop)
  let mut path1 : (Array route.relay.Hop) := default
  if origin.marked then
    path1 := #v[({ node := origin, session := (0 : UInt64) } : route.relay.Hop), hop].toArray
  else
    path1 := #v[hop].toArray
  let own := ({ path := path1, draining := false, priority := (127 : Int8), cost := (0 : UInt64), marked := origin.marked } : route.relay.Offer)
  let mut t19 : Bool := default
  if own.marked then
    t19 := upstream
  else
    t19 := false
  return if !t19 then some own else none

def route.relay.names.closure0 (arg1 : UInt64) (hop : route.relay.Hop) : Bool := Id.run do
  let t5 := arg1
  return decide (hop.node.relay = t5)

def route.relay.names (path1 : (Array route.relay.Hop)) (relay : UInt64) : Bool := Id.run do
  let t4 := path1.toList
  return t4.any (route.relay.names.closure0 relay)

def route.relay.Offer.onward (self : route.relay.Offer) (me : route.relay.NodeId) (session : UInt64) (to : route.relay.NodeId) (upstream : Bool) : (Option route.relay.Offer) := Id.run do
  let t11 := self.path
  let t9 := t11
  if route.relay.names t9 to.relay then
    return (none : (Option route.relay.Offer))
  else if self.marked then
    if upstream then
      return (none : (Option route.relay.Offer))
    else
      let mut t21 := self.path
      let mut path1 := ((t21.toList) ++ (#v[({ node := me, session := session } : route.relay.Hop)].toList)).toArray
      let mut t29 := self
      return (some ({ path := path1, draining := t29.draining, priority := t29.priority, cost := t29.cost, marked := t29.marked } : route.relay.Offer) : (Option route.relay.Offer))
  else
    let mut t21 := self.path
    let mut path1 := ((t21.toList) ++ (#v[({ node := me, session := session } : route.relay.Hop)].toList)).toArray
    let mut t29 := self
    return (some ({ path := path1, draining := t29.draining, priority := t29.priority, cost := t29.cost, marked := t29.marked } : route.relay.Offer) : (Option route.relay.Offer))

def route.relay.floor_of (hop : route.relay.Hop) (far : route.relay.NodeId) : ((UInt64 × UInt64) × UInt64) :=
  ((hop.node.relay, far.relay), hop.session)

def route.relay.pairs.closure0 (arg1 : Unit) (pair : (Array route.relay.Hop)) : Rust.M ((UInt64 × UInt64) × UInt64) := do
  let t4 : UInt64 := 1
  let t5 := UInt64.ofNat pair.size
  unless t4 < t5 do throw s!"index out of bounds: the len is {t5} but the index is {t4}"
  let t8 : UInt64 := 0
  let t9 := UInt64.ofNat pair.size
  unless t8 < t9 do throw s!"index out of bounds: the len is {t9} but the index is {t8}"
  return route.relay.floor_of pair[t4.toNat]! pair[t8.toNat]!.node

def route.relay.pairs (path1 : (Array route.relay.Hop)) : Rust.M (List (Rust.Lazy ((UInt64 × UInt64) × UInt64))) := do
  return Rust.lazyMap (route.relay.pairs.closure0 ()) (Rust.lazy (← Rust.windows path1 (2 : UInt64)))

def route.relay.Here.arrive.closure0.closure0 (arg1 : UInt64) (highest : UInt64) : Bool := Id.run do
  let t5 := arg1
  return decide (t5 ≤ highest)

def route.relay.Here.arrive.closure0 (arg1 : (Rust.BTreeMap (UInt64 × UInt64) UInt64)) (arg2 : ((UInt64 × UInt64) × UInt64)) : Bool := Id.run do
  let pair := arg2.1
  let «at» := arg2.2
  let t11 := arg1
  let t8 := pair
  return Option.any (route.relay.Here.arrive.closure0.closure0 «at») (t11.get t8)

def route.relay.Here.arrive.closure1 (arg1 : (Rust.BTreeMap route.relay.Hop route.relay.NodeId)) (hop : route.relay.Hop) : Bool := Id.run do
  let t5 := arg1
  return t5.containsKey hop

def route.relay.Here.arrive.closure2 (arg1 : (Rust.BTreeSet route.relay.NodeId)) (hop : route.relay.Hop) : Bool := Id.run do
  let t6 := arg1
  let t5 := hop.node
  return t6.contains t5

deriving instance BEq for route.relay.Role

deriving instance BEq for route.relay.Port

def route.relay.Here.arrive (self : route.relay.Here) (port : route.relay.Port) (draining : Bool) (offer : route.relay.Offer) : Rust.M (Option route.relay.Offer) := do
  let t11 := offer.path
  let t9 := t11
  let t7 := (← route.relay.pairs t9)
  let t58 := self.closed
  let floored := (← Rust.lazyAny (pure ∘ (route.relay.Here.arrive.closure0 t58)) t7)
  let t18 := offer.path
  if (UInt64.ofNat t18.size) ≥ 32 then
    return (none : (Option route.relay.Offer))
  else if floored then
    return (none : (Option route.relay.Offer))
  else
    let t25 := offer.path
    let t23 := t25.toList
    let t59 := self.dead
    if t23.any (route.relay.Here.arrive.closure1 t59) then
      return (none : (Option route.relay.Offer))
    else
      let t31 := offer.path
      let mut t33 : Bool := default
      if offer.draining then
        t33 := true
      else if draining then
        t33 := true
      else
        let t39 := offer.path
        let t37 := t39.toList
        let t60 := self.draining
        t33 := t37.any (route.relay.Here.arrive.closure2 t60)
      let t47 := Rust.branch (Rust.checkedAdd offer.cost port.cost)
      let t43 := min offer.priority port.priority
      match t47 with
      | .Continue t47_0 =>
        let val := t47_0
        let mut t56 : Bool := default
        if offer.marked then
          t56 := true
        else
          t56 := port.upstream
        return (some ({ path := t31, draining := t33, priority := t43, cost := val, marked := t56 } : route.relay.Offer) : (Option route.relay.Offer))
      | .Break t47_01 =>
        return (none : (Option route.relay.Offer))

def route.relay.order {N : Type} [Inhabited N] [DecidableEq N] [Ord N] (best : (route.relay.Best N)) (current : (Option N)) : Rust.M (Bool × (Rust.Reverse Int8) × UInt64 × Bool × Bool × UInt64 × route.relay.NodeId × N) := do
  let t6 := best.offer.rank
  let draining := t6.1
  let priority := t6.2.1
  let cost := t6.2.2
  let t19 := best.offer.path
  let t25 := best.offer.path
  let t28 := "a heard route names its sender"
  let t22 := (← Rust.expect (t25.back?) t28)
  return (draining, priority, cost, best.offer.marked, decide (current ≠ (some best.via : (Option N))), UInt64.ofNat t19.size, t22.node, best.via)

def route.relay.Claim.rank {A : Type} [Inhabited A] [DecidableEq A] [rustTrait'0'0 : route.Item A] (self : (route.relay.Claim A)) : (Bool × (Rust.Reverse Int8) × UInt64) :=
  (self.draining, ({ x0 := self.priority } : (Rust.Reverse Int8)), self.cost)

def route.relay.Claim.Clone.clone {A : Type} [Inhabited A] [rustClone'0 : Rust.Clone A] (self : (route.relay.Claim A)) : Rust.M (route.relay.Claim A) := do
  let t4 := self.item
  let t7 := self.cost
  let t10 := self.priority
  let t13 := self.draining
  let t16 := self.unavailable
  let t19 := self.chain
  let t22 := self.marked
  return ({ item := (← (@Rust.Clone.clone _ rustClone'0) t4), cost := t7, priority := t10, draining := t13, unavailable := t16, chain := t19, marked := t22 } : (route.relay.Claim A))

def route.relay.Claim.lowered {A : Type} [Inhabited A] [DecidableEq A] [rustTrait'0'0 : route.Item A] [rustClone'0 : Rust.Clone A] (self : (route.relay.Claim A)) («by» : UInt64) : Rust.M (route.relay.Claim A) := do
  let t3 := (← route.Item.lowered self.item «by»)
  let t6 := (← (route.relay.Claim.Clone.clone (rustClone'0 := rustClone'0)) self)
  return ({ item := t3, cost := t6.cost, priority := t6.priority, draining := t6.draining, unavailable := t6.unavailable, chain := t6.chain, marked := t6.marked } : (route.relay.Claim A))

def route.relay.Claim.joined {A : Type} [Inhabited A] [DecidableEq A] [rustTrait'0'0 : route.Item A] (self : (route.relay.Claim A)) (route1 : route.relay.Offer) : ((Bool × (Rust.Reverse Int8) × UInt64) × Bool) := Id.run do
  let t6 := route1.rank
  let draining := t6.1
  let priority := t6.2.1.x0
  let cost := t6.2.2
  let mut t9 : Bool := default
  if draining then
    t9 := true
  else
    t9 := self.draining
  let rank := (t9, ({ x0 := min priority self.priority } : (Rust.Reverse Int8)), min (Rust.saturatingAdd cost self.cost) 4611686018427387903)
  let mut t20 : Bool := default
  if self.marked then
    t20 := true
  else
    t20 := route1.marked
  return (rank, t20)

def route.relay.Claim.over {A : Type} [Inhabited A] [DecidableEq A] [rustTrait'0'0 : route.Item A] [rustClone'0 : Rust.Clone A] (self : (route.relay.Claim A)) (route1 : route.relay.Offer) : Rust.M (route.relay.Claim A) := do
  let t7 := self.joined route1
  let draining := t7.1.1
  let priority := t7.1.2.1.x0
  let cost := t7.1.2.2
  let marked := t7.2
  let t14 := (← (route.relay.Claim.Clone.clone (rustClone'0 := rustClone'0)) self)
  return ({ item := t14.item, cost := cost, priority := priority, draining := draining, unavailable := t14.unavailable, chain := t14.chain, marked := marked } : (route.relay.Claim A))

def route.relay.stamp (chain : (Array UInt64)) (me : UInt64) (forwards : Bool) : (Array UInt64) := Id.run do
  let mut chain := chain
  if forwards then
    let t9 := chain
    let t14 := me
    if (t9.back?) ≠ (some t14 : (Option UInt64)) then
      chain := chain.push me
      return chain
    else
      return chain
  else
    return chain

def route.relay.Claim.exported {A : Type} [Inhabited A] [DecidableEq A] [rustTrait'0'0 : route.Item A] [rustClone'0 : Rust.Clone A] (self : (route.relay.Claim A)) (me : UInt64) (forwards : Bool) (upstream : Bool) : Rust.M (Option (route.relay.Claim A)) := do
  if upstream then
    if self.marked then
      return (none : (Option (route.relay.Claim A)))
    else
      let mut claim := (← (route.relay.Claim.Clone.clone (rustClone'0 := rustClone'0)) self)
      let mut r := route.relay.stamp claim.chain me forwards
      claim := { claim with chain := r }
      return if decide ((UInt64.ofNat claim.chain.size) < 32) then some claim else none
  else
    let mut claim := (← (route.relay.Claim.Clone.clone (rustClone'0 := rustClone'0)) self)
    let mut r := route.relay.stamp claim.chain me forwards
    claim := { claim with chain := r }
    return if decide ((UInt64.ofNat claim.chain.size) < 32) then some claim else none

def route.relay.takes.closure0 (arg1 : (UInt64 × (Array UInt64))) (arg2 : (UInt64 × UInt64)) : Rust.M Bool := do
  let «at» := arg2.1
  let relay := arg2.2
  let t15 := arg1.1
  if relay ≠ t15 then
    let t16 := arg1.2
    let t10 := (← Rust.sliceTo t16 «at»)
    return !(t10.contains relay)
  else
    return false

def route.relay.takes (chain : (Array UInt64)) (me : UInt64) (forwards : Bool) : Rust.M Bool := do
  let t6 := Rust.enumerate (chain.toList)
  let once := (← List.allM (route.relay.takes.closure0 (me, chain)) t6)
  if once then
    let t14 := UInt64.ofNat chain.size
    let t16 := if forwards then (1 : UInt64) else 0
    return decide ((← t14 +? t16) < 32)
  else
    return false

def route.relay.Claim.adopted {A : Type} [Inhabited A] [DecidableEq A] [rustTrait'0'0 : route.Item A] [rustClone'0 : Rust.Clone A] (self : (route.relay.Claim A)) (me : UInt64) (forwards : Bool) (port : route.relay.Port) : Rust.M (Option (route.relay.Claim A)) := do
  let t10 := self.chain
  let t8 := t10
  let d := (← route.relay.takes t8 me forwards)
  if d then
    let mut claim := (← (route.relay.Claim.Clone.clone (rustClone'0 := rustClone'0)) self)
    claim := { claim with cost := min (Rust.saturatingAdd claim.cost port.cost) 4611686018427387903 }
    claim := { claim with priority := min claim.priority port.priority }
    claim := { claim with marked := claim.marked || port.upstream }
    let r := route.relay.stamp claim.chain me forwards
    claim := { claim with chain := r }
    return (some claim : (Option (route.relay.Claim A)))
  else
    return (none : (Option (route.relay.Claim A)))

def route.relay.claim_order {A : Type} [Inhabited A] [DecidableEq A] [rustTrait'0'0 : route.Item A] (claim : (route.relay.Claim A)) (route1 : (Option route.relay.Offer)) (origin : route.relay.NodeId) : Rust.M ((Bool × (Rust.Reverse Int8) × UInt64) × Bool × UInt64 × route.relay.NodeId) := do
  let mut t6 : ((Bool × (Rust.Reverse Int8) × UInt64) × Bool) := default
  match route1 with
  | none =>
    t6 := (claim.rank, claim.marked)
  | some route2 =>
    t6 := claim.joined route2
  let rank := t6.1
  let marked := t6.2
  let t15 := UInt64.ofNat claim.chain.size
  let t17 := if route1.isSome then (1 : UInt64) else 0
  let taken := (← t15 +? t17)
  return (rank, marked, taken, origin)

def route.relay.precedence {A : Type} [Inhabited A] [DecidableEq A] [rustTrait'0'0 : route.Item A] (item : A) : Rust.M (UInt64 × (Rust.Reverse UInt64)) := do
  let t2 := (← route.Item.above item)
  return (t2, ({ x0 := (← route.Item.epoch item) } : (Rust.Reverse UInt64)))

def route.relay.debounce (hop : Rust.Duration) : Rust.Duration :=
  Rust.Duration.saturatingMul hop ((32 : UInt64).toUInt32)

end moq_net
