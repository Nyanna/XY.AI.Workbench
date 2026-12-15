use crate::a::evict_key::EvictKey;
use crate::a::evict_reason::EvictReason;
use crate::i::eviction::Eviction;
use crate::f::eviction_outcome::EvictionOutcome;
use crate::tests::impl_fx_eviction_add::a::fx_eviction::fx_eviction::FxEviction;
use crate::b::pin::PinPin;
use crate::a::tier_eviction::TierEviction;
use crate::c::track_spec::TrackSpec;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::victims::victims;
use std::mem::drop;
use crate::a::evict_reason::EvictReason::SpaceNeed;
use crate::a::tier_eviction::TierEviction::Ram;

#[test]
fn planned_victim_pinned_meanwhile_is_neither_evicted_nor_skipped() {
    let fx = FxEviction::new();
    fx.add(1, Ram, 100, 1.0, 0);
    fx.add(2, Ram, 100, 2.0, 0);
    let pin = fx.ev.pin(EvictKey(1)).unwrap();
    let out = fx
        .ev
        .run(Ram, vec![EvictKey(1), EvictKey(2)], SpaceNeed);
    assert_eq!(victims(& out), vec![2]);
    assert!(out.skipped.is_empty());
    assert!(fx.ev.contains(EvictKey(1)));
    drop(pin);
}
