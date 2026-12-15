use crate::a::arena_kind::ArenaKind;
use crate::a::evict_key::EvictKey;
use crate::i::eviction::Eviction;
use crate::f::eviction_outcome::EvictionOutcome;
use crate::tests::impl_fx_eviction_add::a::fx_eviction::fx_eviction::FxEviction;
use crate::a::generation::Generation;
use crate::b::region_error::RegionError;
use crate::b::region_handle::RegionHandle;
use crate::a::tier_eviction::TierEviction;
use crate::c::track_spec::TrackSpec;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::victims::victims;
use crate::a::arena_kind::ArenaKind::Weights;
use crate::a::tier_eviction::TierEviction::Ram;

#[test]
fn reclaim_drops_entries_of_unknown_arena() {
    let fx = FxEviction::new();
    let mut spec = fx.spec(1, Ram, 10, 1.0);
    let real = spec.region;
    spec.region = RegionHandle::new(
            Weights,
            real.offset(),
            real.len(),
            real.generation(),
        )
        .unwrap();
    fx.ev.track(EvictKey(1), spec, fx.at(0));
    let out = fx.ev.evict_idle(Ram, fx.at(1000));
    assert_eq!(victims(& out), vec![1]);
    assert_eq!(fx.ev.deferred_bytes(TierEviction::Ram), 10);
    assert_eq!(fx.reclaim_all(), 0);
    assert_eq!(fx.ev.deferred_bytes(TierEviction::Ram), 0);
    assert!(fx.in_table(& real));
    assert!(fx.is_live(& real));
}
