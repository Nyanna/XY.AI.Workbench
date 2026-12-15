use crate::i::eviction::Eviction;
use crate::f::eviction_outcome::EvictionOutcome;
use crate::tests::impl_fx_eviction_add::a::fx_eviction::fx_eviction::FxEviction;
use crate::a::tier_eviction::TierEviction;
use crate::c::track_spec::TrackSpec;
use std::default::Default;
use crate::a::tier_eviction::TierEviction::Ram;
use crate::a::tier_eviction::TierEviction::Vram;

#[test]
fn tick_without_work_is_empty() {
    let fx = FxEviction::new();
    fx.add(1, Vram, 10, 1.0, 0);
    fx.add(2, Ram, 10, 1.0, 0);
    assert_eq!(fx.ev.tick(fx.at(1)), EvictionOutcome::default());
}
