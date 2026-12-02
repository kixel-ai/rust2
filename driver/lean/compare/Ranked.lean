import KioPureMachine
open Std.Do
open Rust (Spec)
open kio_pure_machine

namespace kio_pure_machine.warm_settle

/-- What a relay's number and size need for its helpers not to fail. -/
@[simp] def Numbered {N : UInt64} (self : Relay N) : Prop := N ≤ 16 ∧ 1 ≤ self.id ∧ self.id ≤ 16

/-- A relay whose route, if any, leads through one of its `N` relays. -/
@[simp] def Routed {N : UInt64} (self : Relay N) : Prop :=
  ∀ hop cost, self.route = some (hop, cost) → 1 ≤ hop ∧ hop.toUInt64 ≤ N

/-- Every warm copy among `cs` ranks below `mine`. -/
@[simp] def Below (mine : UInt32) (cs : Array Choice) : Prop := ∀ c ∈ cs, c.copy → c.rank < mine

@[spec] theorem bit_ok {r : UInt8} : ⦃⌜1 ≤ r ∧ r ≤ 16⌝⦄ bit r ⦃⇓ _ => ⌜True⌝⦄ := by
  rust_spec [bit]

@[spec] theorem link_ok {N : UInt64} (self : Relay N) {r : UInt8} :
    ⦃⌜1 ≤ r ∧ r.toUInt64 ≤ N⌝⦄ self.link r ⦃⇓ _ => ⌜True⌝⦄ := by
  rust_spec [Relay.link]

@[spec] theorem heard_ok {N : UInt64} (self : Relay N) {r : UInt8} :
    ⦃⌜1 ≤ r ∧ r.toUInt64 ≤ N⌝⦄ self.heard' r ⦃⇓ _ => ⌜True⌝⦄ := by
  rust_spec [Relay.heard']

@[spec] theorem is_open_ok {N : UInt64} (self : Relay N) {r : UInt8} :
    ⦃⌜1 ≤ r ∧ r.toUInt64 ≤ N⌝⦄ self.is_open r ⦃⇓ _ => ⌜True⌝⦄ := by
  rust_spec [Relay.is_open]

@[spec] theorem down_ok {N : UInt64} (self : Relay N) {r : UInt8} :
    ⦃⌜1 ≤ r ∧ r.toUInt64 ≤ N⌝⦄ self.down r ⦃⇓ _ => ⌜True⌝⦄ := by
  rust_spec [Relay.down]

@[spec] theorem pull_ok {N : UInt64} (self : Relay N) {r : UInt8} :
    ⦃⌜Numbered self ∧ 1 ≤ r ∧ r.toUInt64 ≤ N⌝⦄ self.pull r ⦃⇓ _ => ⌜True⌝⦄ := by
  rust_spec [Relay.pull]

theorem mine_loop_ok {N : UInt64} (self : Relay N) (rank : UInt32) (d : UInt8) :
    ⦃⌜N ≤ 16 ∧ 1 ≤ d⌝⦄ self.mine_loop rank d ⦃⇓ _ => ⌜True⌝⦄ := by
  rw [Relay.mine_loop]
  rust_spec [mine_loop_ok]
termination_by N.toNat + 1 - d.toNat
decreasing_by all_goals rust_arith

@[spec] theorem mine_ok {N : UInt64} (self : Relay N) : ⦃⌜N ≤ 16⌝⦄ self.mine ⦃⇓ _ => ⌜True⌝⦄ := by
  rust_spec [Relay.mine, mine_loop_ok]

-- The loop's body, with three `match`es, nests deeper than Lean's default allows.
set_option maxRecDepth 2048 in
/-- The options loop, from relay `s` on, keeps every warm copy below `mine`. -/
theorem options_loop_ok {N : UInt64} (self : Relay N) (u : Option UInt8) (mine : UInt32)
    (choices : Array Choice) (s : UInt8) :
    ⦃⌜Numbered self ∧ 1 ≤ s ∧ Below mine choices⌝⦄ self.options_loop u mine choices s
    ⦃⇓ v => ⌜Below mine v⌝⦄ := by
  rw [Relay.options_loop]
  rust_spec [options_loop_ok]
termination_by N.toNat + 1 - s.toNat
decreasing_by all_goals rust_arith

/-- Every warm copy a relay may pull feeds a reader ranked strictly below every reader it
feeds itself: `options` returns, and each copy among its choices ranks below `mine`. -/
theorem options_rank_below {N : UInt64} (self : Relay N) (hn : Numbered self) (hr : Routed self)
    (u : Option UInt8) :
    ∃ mine, self.mine = pure mine ∧ Spec (self.options u) fun v => ∀ c ∈ v, c.copy → c.rank < mine := by
  obtain ⟨mine, hmine, -⟩ := Rust.Spec.of_triple (mine_ok self) hn.1
  refine ⟨mine, hmine, Rust.Spec.of_triple (P := Routed self) ?_ hr⟩
  rust_spec [Relay.options, hmine, options_loop_ok]

-- Fails if the proof, or anything it reaches in the translation or `Rust.lean`, rests on
-- `sorry` or an `axiom` beyond Lean's own; a declared axiom is no warning, so
-- `-DwarningAsError` alone would pass it.
/--
info: 'kio_pure_machine.warm_settle.options_rank_below' depends on axioms: [propext, Classical.choice, Quot.sound]
-/
#guard_msgs in
#print axioms options_rank_below

end kio_pure_machine.warm_settle
