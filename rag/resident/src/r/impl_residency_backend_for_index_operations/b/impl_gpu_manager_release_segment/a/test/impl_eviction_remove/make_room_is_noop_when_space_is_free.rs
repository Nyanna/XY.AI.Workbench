use crate::a::evict_key::EvictKey;
use crate::i::eviction::Eviction;
use crate::a::eviction_error::EvictionError;
use crate::f::eviction_outcome::EvictionOutcome;
use crate::tests::impl_fx_eviction_add::a::fx_eviction::fx_eviction::FxEviction;
use crate::g::table_swap::TableSwap;
use crate::a::tier_eviction::TierEviction;
use crate::c::track_spec::TrackSpec;
use std::default::Default;
use std::result::Result::Ok;
use crate::a::tier_eviction::TierEviction::Ram;

#[test]
fn make_room_is_noop_when_space_is_free() {
    let fx = FxEviction::new();
    fx.add(1, Ram, 300, 1.0, 0);
    let table_epoch = fx.swap.published_epoch();
    assert_eq!(fx.ev.make_room(TierEviction::Ram, 0), Ok(EvictionOutcome::default()));
    assert_eq!(fx.ev.make_room(TierEviction::Ram, 700), Ok(EvictionOutcome::default()));
    assert!(fx.ev.contains(EvictKey(1)));
    assert_eq!(fx.swap.published_epoch(), table_epoch);
}
