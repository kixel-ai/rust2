import MoqNet

open Std.Do
open Rust (Spec)

namespace moq_net.route.relay

private def windowFloor (pair : Array Hop) : (UInt64 × UInt64) × UInt64 :=
  floor_of pair[1]! pair[0]!.node

private def pathFloors (path : Array Hop) : List ((UInt64 × UInt64) × UInt64) :=
  (List.range (path.size + 1 - 2)).map (fun i => path.extract i (i + 2)) |>.map windowFloor

private theorem windowFloor_spec (pair : Array Hop) (h : pair.size = 2) :
    ⦃⌜True⌝⦄ pairs.closure0 () pair ⦃⇓ v => ⌜v = windowFloor pair⌝⦄ := by
  rust_spec [pairs.closure0, h] <;> rfl

@[spec] private theorem pairs_spec (path : Array Hop)
    (Q : PostCond (List (Rust.Lazy ((UInt64 × UInt64) × UInt64))) _) :
    ⦃Q.1 (Rust.lazy (pathFloors path))⦄ pairs path ⦃Q⦄ := by
  have map_windows : Rust.lazyMap (pairs.closure0 ())
      (Rust.lazy ((List.range (path.size + 1 - 2)).map fun i => path.extract i (i + 2))) =
      Rust.lazy (pathFloors path) := by
    apply Rust.lazyMap_ready
    exact fun pair hp =>
      Rust.Spec.of_triple (windowFloor_spec pair (Rust.window_size (by decide) hp)) trivial
  rust_spec [pairs, map_windows]

private theorem windowFloor_at (path : Array Hop) (i : Nat) (hi : i + 1 < path.size) :
    windowFloor (path.extract i (i + 2)) = floor_of path[i + 1] (path[i]'(by omega)).node := by
  have hsize : (path.extract i (i + 2)).size = 2 := by
    rw [Array.size_extract_of_le (by omega)]
    omega
  rw [windowFloor, getElem!_pos _ 1 (by omega), getElem!_pos _ 0 (by omega)]
  simp

private def floored (closed : Rust.BTreeMap (UInt64 × UInt64) UInt64) (path : Array Hop) : Bool :=
  (pathFloors path).any (Here.arrive.closure0 closed)

private theorem floor_seen (closed : Rust.BTreeMap (UInt64 × UInt64) UInt64)
    (path : Array Hop) (i : Nat) (hi : i + 1 < path.size) (highest : UInt64)
    (hget : closed.get (floor_of path[i + 1] (path[i]'(by omega)).node).1 = some highest)
    (hle : path[i + 1].session ≤ highest) :
    floored closed path = true := by
  apply List.any_eq_true.mpr
  refine ⟨windowFloor (path.extract i (i + 2)), ?_, ?_⟩
  · have imem : i ∈ List.range (path.size + 1 - 2) := List.mem_range.mpr (by omega)
    exact List.mem_map_of_mem (List.mem_map_of_mem imem)
  · rw [windowFloor_at path i hi]
    let edge := floor_of path[i + 1] (path[i]'(by omega)).node
    change (closed.get edge.1).any (fun highest => decide (edge.2 ≤ highest)) = true
    rw [show closed.get edge.1 = some highest from hget]
    simpa [edge, floor_of] using hle

private theorem arrive_spec (self : Here) (port : Port) (draining : Bool) (offer : Offer) :
    ⦃⌜True⌝⦄ self.arrive port draining offer
    ⦃⇓ result => ⌜floored self.closed offer.path → result = none⌝⦄ := by
  rust_spec [Here.arrive] <;> simp_all +zetaDelta [floored]

/-- Adding dead keys leaves arrival unchanged when each newly dead path hop has an incoming
window whose stored floor covers its session. The first hop alone has no incoming window. -/
theorem Here.arrive_dead_hop_floor (self : Here) (port : Port) (draining : Bool) (offer : Offer)
    (dead : Rust.BTreeMap Hop NodeId) (extendsDead : self.dead.keys ⊆ dead.keys)
    (covered : ∀ hop ∈ offer.path, dead.containsKey hop → ¬ self.dead.containsKey hop →
      ∃ (i : Nat) (hi : i + 1 < offer.path.size) (highest : UInt64),
        offer.path[i + 1] = hop ∧
        self.closed.get (floor_of hop (offer.path[i]'(by omega)).node).1 =
          some highest ∧ hop.session ≤ highest) :
    Spec (self.arrive port draining offer) fun result =>
      { self with dead := dead }.arrive port draining offer = pure result := by
  obtain ⟨result, hresult, hrefused⟩ := Rust.Spec.of_triple (arrive_spec self port draining offer) trivial
  refine ⟨result, hresult, ?_⟩
  change { self with dead := dead }.arrive port draining offer = pure result
  rcases Classical.em (floored self.closed offer.path = true) with hfloor | hfloor
  · obtain ⟨_, hnew, hnewRefused⟩ :=
      Rust.Spec.of_triple (arrive_spec { self with dead := dead } port draining offer) trivial
    rw [hnew, hnewRefused hfloor, hrefused hfloor]
  · have same_dead : offer.path.toList.any (Here.arrive.closure1 dead) =
        offer.path.toList.any (Here.arrive.closure1 self.dead) := by
      change offer.path.toList.any (dead.containsKey ·) =
        offer.path.toList.any (self.dead.containsKey ·)
      apply Bool.eq_iff_iff.mpr
      simp only [List.any_eq_true, Array.mem_toList_iff]
      constructor
      · rintro ⟨hop, hm, hd⟩
        by_cases old : self.dead.containsKey hop
        · exact ⟨hop, hm, old⟩
        · obtain ⟨i, hi, highest, rfl, hget, hle⟩ := covered hop hm hd old
          exact (hfloor (floor_seen self.closed offer.path i hi highest hget hle)).elim
      · rintro ⟨hop, hm, hd⟩
        exact ⟨hop, hm, Rust.BTreeMap.containsKey_mono extendsDead hd⟩
    rw [← hresult]
    simp [Here.arrive, same_dead]

-- Check the proof and its dependencies for axioms beyond Lean's standard three.
/--
info: 'moq_net.route.relay.Here.arrive_dead_hop_floor' depends on axioms: [propext, Classical.choice, Quot.sound]
-/
#guard_msgs in
#print axioms Here.arrive_dead_hop_floor

end moq_net.route.relay
