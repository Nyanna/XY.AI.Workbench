use crate::a::evict_key::EvictKey;
use crate::i::eviction::Eviction;
#[cfg(test)]
use crate::l::impl_fx_eviction_add::a::fx_eviction::fx_eviction::FxEviction;
use crate::a::tier_eviction::TierEviction;
use crate::c::track_spec::TrackSpec;
use std::option::Option::Some;

#[test]
fn track_corrects_invalid_cost_and_zero_size() {
    let fx = FxEviction::new();
    fx.add(1, TierEviction::Ram, 10, f64::NAN, 0);
    fx.add(2, TierEviction::Ram, 10, -3.0, 0);
    fx.add(3, TierEviction::Ram, 10, f64::INFINITY, 0);
    fx.add(4, TierEviction::Ram, 0, 3.0, 0);
    for id in 1..=3 {
        assert_eq!(fx.ev.priority(EvictKey(id)), Some(0.0));
    }
    assert_eq!(fx.ev.priority(EvictKey(4)), Some(3.0));
    assert_eq!(fx.ev.bytes(TierEviction::Ram), 30);
}
