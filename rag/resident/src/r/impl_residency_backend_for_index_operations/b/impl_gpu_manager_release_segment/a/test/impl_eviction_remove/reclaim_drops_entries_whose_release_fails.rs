use crate::f::allocator::Allocator;
use crate::b::allocator_error::AllocatorError;
use crate::g::allocator_set::AllocatorSet;
use crate::a::arena_kind::ArenaKind;
use crate::i::eviction::Eviction;
use crate::f::eviction_outcome::EvictionOutcome;
#[cfg(test)]
use crate::l::impl_fx_eviction_add::a::fx_eviction::fx_eviction::FxEviction;
use crate::b::region_handle::RegionHandle;
use crate::a::tier_eviction::TierEviction;
use crate::c::track_spec::TrackSpec;

#[test]
fn reclaim_drops_entries_whose_release_fails() {
    let fx = FxEviction::new();
    let spec = fx.add(1, TierEviction::Ram, 10, 1.0, 0);
    fx.ev.evict_idle(TierEviction::Ram, fx.at(1000));
    fx.allocators
        .allocator(ArenaKind::IndexSegments)
        .unwrap()
        .free(&spec.region)
        .unwrap();
    assert_eq!(fx.reclaim_all(), 0);
    assert_eq!(fx.ev.deferred_bytes(TierEviction::Ram), 0);
    assert_eq!(fx.reclaim_all(), 0);
}
