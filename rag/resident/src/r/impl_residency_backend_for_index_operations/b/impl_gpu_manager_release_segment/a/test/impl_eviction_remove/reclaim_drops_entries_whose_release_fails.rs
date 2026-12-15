use crate::f::allocator::Allocator;
use crate::b::allocator_error::AllocatorError;
use crate::g::allocator_set::AllocatorSet;
use crate::a::arena_kind::ArenaKind;
use crate::i::eviction::Eviction;
use crate::f::eviction_outcome::EvictionOutcome;
use crate::tests::impl_fx_eviction_add::a::fx_eviction::fx_eviction::FxEviction;
use crate::b::region_handle::RegionHandle;
use crate::a::tier_eviction::TierEviction;
use crate::c::track_spec::TrackSpec;
use crate::a::arena_kind::ArenaKind::IndexSegments;
use crate::a::tier_eviction::TierEviction::Ram;

#[test]
fn reclaim_drops_entries_whose_release_fails() {
    let fx = FxEviction::new();
    let spec = fx.add(1, Ram, 10, 1.0, 0);
    fx.ev.evict_idle(Ram, fx.at(1000));
    fx.allocators
        .allocator(IndexSegments)
        .unwrap()
        .free(&spec.region)
        .unwrap();
    assert_eq!(fx.reclaim_all(), 0);
    assert_eq!(fx.ev.deferred_bytes(TierEviction::Ram), 0);
    assert_eq!(fx.reclaim_all(), 0);
}
