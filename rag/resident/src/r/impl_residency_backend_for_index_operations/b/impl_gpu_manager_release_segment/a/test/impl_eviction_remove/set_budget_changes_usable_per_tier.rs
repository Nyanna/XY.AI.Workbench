use crate::i::eviction::Eviction;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::fx_eviction::FxEviction;
use crate::a::tier_budget::TierBudget;
use crate::a::tier_eviction::TierEviction;
use crate::a::tier_eviction::TierEviction::Ram;

#[test]
fn set_budget_changes_usable_per_tier() {
    let fx = FxEviction::new();
    assert_eq!(fx.ev.usable(TierEviction::Vram), 1000);
    fx.ev.set_budget(Ram, TierBudget::new(500, 100, 50));
    assert_eq!(fx.ev.usable(Ram), 350);
    assert_eq!(fx.ev.usable(TierEviction::Vram), 1000);
}
