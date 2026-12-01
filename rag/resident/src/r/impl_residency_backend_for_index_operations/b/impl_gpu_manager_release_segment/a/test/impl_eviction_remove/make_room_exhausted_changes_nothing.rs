use crate::a::evict_key::EvictKey;
use crate::i::eviction::Eviction;
use crate::a::eviction_error::EvictionError;
use crate::f::eviction_outcome::EvictionOutcome;
#[cfg(test)]
use crate::l::impl_fx_eviction_add::a::fx_eviction::fx_eviction::FxEviction;
use crate::h::mapping_store::MappingStore;
use crate::b::pin::Pin;
use crate::g::table_swap::TableSwap;
use crate::a::tier_budget::TierBudget;
use crate::a::tier_eviction::TierEviction;
use crate::c::track_spec::TrackSpec;
use std::mem::drop;

#[test]
fn make_room_exhausted_changes_nothing() {
    let fx = FxEviction::new();
    fx.ev.set_budget(TierEviction::Ram, TierBudget::new(400, 0, 0));
    fx.add(1, TierEviction::Ram, 100, 1.0, 0);
    let pin = fx.ev.pin(EvictKey(1)).unwrap();
    let summary = TrackSpec {
        summary: true,
        ..fx.spec(2, TierEviction::Ram, 100, 1.0)
    };
    fx.ev.track(EvictKey(2), summary, fx.at(0));
    fx.add(3, TierEviction::Ram, 100, 1.0, 0);
    fx.add(4, TierEviction::Vram, 500, 1.0, 0);
    let table_epoch = fx.swap.published_epoch();
    let map_epoch = fx.store.epoch();
    let err = fx.ev.make_room(TierEviction::Ram, 500).unwrap_err();
    assert_eq!(err, EvictionError::Exhausted { requested : 500, available : 200 });
    assert_eq!(fx.ev.len(), 4);
    assert_eq!(fx.ev.occupancy(TierEviction::Ram), 300);
    assert_eq!(fx.ev.floor(TierEviction::Ram), 0.0);
    assert_eq!(fx.swap.published_epoch(), table_epoch);
    assert_eq!(fx.store.epoch(), map_epoch);
    drop(pin);
}
