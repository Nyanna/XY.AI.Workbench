use crate::i::eviction::Eviction;
use crate::tests::impl_fx_eviction_add::a::fx_eviction::fx_eviction::FxEviction;
use crate::a::tier_budget::TierBudget;
use crate::a::tier_eviction::TierEviction;
use crate::c::track_spec::TrackSpec;
use crate::a::tier_eviction::TierEviction::Ram;
use crate::a::tier_eviction::TierEviction::Vram;

pub(crate) fn populate_mixed(fx: &FxEviction) {
    for id in [8, 3, 6, 1, 9, 2, 7] {
        let tier = if id % 2 == 0 { Ram } else { Vram };
        fx.add(id, tier, 100 + id, ((id * 7) % 5) as f64, id % 3);
    }
    fx.ev.set_budget(Vram, TierBudget::new(400, 0, 0));
    fx.ev.set_budget(Ram, TierBudget::new(300, 0, 0));
}
