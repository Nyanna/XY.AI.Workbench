use crate::b::arena_capacities::ArenaCapacities;
use crate::a::arena_kind::ArenaKind;
use crate::a::tier_budget::TierBudget;
use crate::a::arena_kind::ArenaKind::IndexSegments;

impl TierBudget {
    pub(crate) fn for_vram(caps: &ArenaCapacities, generations: u32, headroom: u64) -> Self {
        TierBudget::new(
            caps.get(IndexSegments),
            caps.generation_reserve(generations),
            headroom,
        )
    }
}

#[cfg(test)]
#[path = "test/impl_tier_budget_for_vram.rs"]
mod tests;
