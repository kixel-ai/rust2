import MoqNet

open Std.Do
open Rust (Spec)
open moq_net

namespace moq_net.route.relay

private def windowFloor (pair : Array Hop) : (UInt64 × UInt64) × UInt64 :=
  floor_of pair[1]! pair[0]!.node

private def pathWindows (path : Array Hop) : List (Array Hop) :=
  (List.range (path.size - 1)).map fun i => path.extract i (i + 2)

private theorem windowFloor_spec (pair : Array Hop) (h : pair.size = 2) :
    ⦃⌜True⌝⦄ pairs.closure0 () pair ⦃⇓ v => ⌜v = windowFloor pair⌝⦄ := by
  rust_spec [pairs.closure0, h] <;> rfl

private theorem pairs_spec (path : Array Hop) :
    ⦃⌜True⌝⦄ pairs path ⦃⇓ ps => ⌜ps = Rust.lazy ((pathWindows path).map windowFloor)⌝⦄ := by
  have map_windows : Rust.lazyMap (pairs.closure0 ()) (Rust.lazy (pathWindows path)) =
      Rust.lazy ((pathWindows path).map windowFloor) := by
    apply Rust.lazyMap_ready
    intro pair hp
    have hs : path.size - 1 = path.size + 1 - 2 := by omega
    simp only [pathWindows, hs] at hp
    exact Rust.Spec.of_triple (windowFloor_spec pair (Rust.window_size (by decide) hp)) trivial
  obtain ⟨_, hw, rfl⟩ := Rust.Spec.of_triple (Rust.windows_spec path (2 : UInt64)) (by decide)
  have windows_eq : Rust.windows path (2 : UInt64) = pure (pathWindows path) := by
    change Rust.windows path (2 : UInt64) =
      pure ((List.range (path.size + 1 - 2)).map fun i => path.extract i (i + 2)) at hw
    simpa only [pathWindows, show path.size + 1 - 2 = path.size - 1 by omega] using hw
  simp only [pairs, windows_eq, pure_bind, map_windows]
  intro _
  rfl

private theorem windowFloor_at (path : Array Hop) (i : Nat) (hi : i + 1 < path.size) :
    windowFloor (path.extract i (i + 2)) = floor_of path[i + 1] (path[i]'(by omega)).node := by
  have hsize : (path.extract i (i + 2)).size = 2 := by
    rw [Array.size_extract_of_le (by omega)]
    omega
  rw [windowFloor, getElem!_pos _ 1 (by omega), getElem!_pos _ 0 (by omega)]
  simp

private theorem floor_seen (closed : Rust.BTreeMap (UInt64 × UInt64) UInt64)
    (path : Array Hop) (i : Nat) (hi : i + 1 < path.size) (highest : UInt64)
    (hget : closed.get (floor_of path[i + 1] (path[i]'(by omega)).node).1 = some highest)
    (hle : path[i + 1].session ≤ highest) :
    ((pathWindows path).map windowFloor).any (Here.arrive.closure0 closed) = true := by
  apply List.any_eq_true.mpr
  refine ⟨windowFloor (path.extract i (i + 2)), ?_, ?_⟩
  · have imem : i ∈ List.range (path.size - 1) := List.mem_range.mpr (by omega)
    exact List.mem_map_of_mem (List.mem_map_of_mem imem)
  · rw [windowFloor_at path i hi]
    let edge := floor_of path[i + 1] (path[i]'(by omega)).node
    change (closed.get edge.1).any (fun highest => decide (edge.2 ≤ highest)) = true
    rw [show closed.get edge.1 = some highest from hget]
    simpa [edge, floor_of] using hle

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
  obtain ⟨_, hpairs, rfl⟩ := Rust.Spec.of_triple (pairs_spec offer.path) trivial
  obtain ⟨_, hfloored, rfl⟩ :=
    Rust.Spec.of_triple (Rust.lazyAny_spec (Here.arrive.closure0 self.closed)
      ((pathWindows offer.path).map windowFloor)) trivial
  let floored := ((pathWindows offer.path).map windowFloor).any (Here.arrive.closure0 self.closed)
  change _ = pure floored at hfloored
  have arrival_ok : ⦃⌜True⌝⦄ self.arrive port draining offer ⦃⇓ _ => ⌜True⌝⦄ := by
    simp only [Here.arrive, hpairs, hfloored, pure_bind]
    rust_spec
  obtain ⟨result, hresult, _⟩ := Rust.Spec.of_triple arrival_ok trivial
  refine ⟨result, hresult, ?_⟩
  change { self with dead := dead }.arrive port draining offer = pure result
  rw [← hresult]
  rcases Classical.em (floored = true) with hfloor | hfloor
  · simp [Here.arrive, hpairs, hfloored, hfloor]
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
    simp [Here.arrive, hpairs, hfloored, same_dead]

-- Check the proof and its dependencies for axioms beyond Lean's standard three.
/--
info: 'moq_net.route.relay.Here.arrive_dead_hop_floor' depends on axioms: [propext, Classical.choice, Quot.sound]
-/
#guard_msgs in
#print axioms Here.arrive_dead_hop_floor

end moq_net.route.relay
