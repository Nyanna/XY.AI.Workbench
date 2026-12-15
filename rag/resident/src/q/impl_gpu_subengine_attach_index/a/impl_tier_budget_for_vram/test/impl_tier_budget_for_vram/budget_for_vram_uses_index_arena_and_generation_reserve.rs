use crate::b::arena_capacities::ArenaCapacities;
use crate::a::arena_kind::ArenaKind;
use crate::a::tier_budget::TierBudget;
use std::default::Default;
use crate::a::arena_kind::ArenaKind::IndexSegments;
use crate::a::arena_kind::ArenaKind::Weights;

#[test]
fn budget_for_vram_uses_index_arena_and_generation_reserve() {
    let mut caps = ArenaCapacities::default();
    caps.set(IndexSegments, 1000);
    caps.set(Weights, 5000);
    let b = TierBudget::for_vram(&caps, 4, 50);
    assert_eq!(b, TierBudget::new(1000, 750, 50));
    assert_eq!(b.usable(), 200);
    let single = TierBudget::for_vram(&caps, 1, 0);
    assert_eq!(single, TierBudget::new(1000, 0, 0));
    let zero = TierBudget::for_vram(&caps, 0, 0);
    assert_eq!(zero.reserve, caps.generation_reserve(0));
}
