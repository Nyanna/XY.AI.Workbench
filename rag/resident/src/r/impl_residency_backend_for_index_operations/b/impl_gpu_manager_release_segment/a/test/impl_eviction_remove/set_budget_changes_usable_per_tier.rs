use crate::i::eviction::Eviction;
use crate::tests::impl_fx_eviction_add::a::fx_eviction::fx_eviction::FxEviction;
use crate::a::tier_budget::TierBudget;
use crate::a::tier_eviction::TierEviction;
use crate::a::tier_eviction::TierEviction::Ram;

#[test]
fn set_budget_changes_usable_per_tier() {
    let fx = FxEviction::new();
    assert_eq!(fx.ev.usable(TierEviction::Vram), 1000);
    fx.ev.set_budget(Ram, TierBudget::new(500, 100, 50));
    assert_eq!(fx.ev.usable(TierEviction::Ram), 350);
    assert_eq!(fx.ev.usable(TierEviction::Vram), 1000);
}
