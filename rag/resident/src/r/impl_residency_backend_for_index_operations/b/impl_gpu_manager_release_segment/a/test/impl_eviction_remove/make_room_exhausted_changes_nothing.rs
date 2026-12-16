use crate::a::evict_key::EvictKey;
use crate::i::eviction::Eviction;
use crate::a::eviction_error::EvictionError;
use crate::f::eviction_outcome::EvictionOutcome;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::fx_eviction::FxEviction;
use crate::h::mapping_store::MappingStore;
use crate::b::pin_pin::PinPin;
use crate::g::table_swap::TableSwap;
use crate::a::tier_budget::TierBudget;
use crate::c::track_spec::TrackSpec;
use crate::a::tier_eviction::TierEviction::Ram;
use crate::a::tier_eviction::TierEviction::Vram;
use std::mem::drop;

#[test]
fn make_room_exhausted_changes_nothing() {
    let fx = FxEviction::new();
    fx.ev.set_budget(Ram, TierBudget::new(400, 0, 0));
    fx.add(1, Ram, 100, 1.0, 0);
    let pin = fx.ev.pin(EvictKey(1)).unwrap();
    let summary = TrackSpec {
        summary: true,
        ..fx.spec(2, Ram, 100, 1.0)
    };
    fx.ev.track(EvictKey(2), summary, fx.at(0));
    fx.add(3, Ram, 100, 1.0, 0);
    fx.add(4, Vram, 500, 1.0, 0);
    let table_epoch = fx.swap.published_epoch();
    let map_epoch = fx.store.epoch();
    let err = fx.ev.make_room(Ram, 500).unwrap_err();
    assert_eq!(err, EvictionError::Exhausted { requested : 500, available : 200 });
    assert_eq!(fx.ev.len(), 4);
    assert_eq!(fx.ev.occupancy(Ram), 300);
    assert_eq!(fx.ev.floor(Ram), 0.0);
    assert_eq!(fx.swap.published_epoch(), table_epoch);
    assert_eq!(fx.store.epoch(), map_epoch);
    drop(pin);
}
