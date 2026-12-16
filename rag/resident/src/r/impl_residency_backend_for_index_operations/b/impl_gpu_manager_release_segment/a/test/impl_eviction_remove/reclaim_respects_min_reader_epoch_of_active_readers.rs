use crate::i::eviction::Eviction;
use crate::f::eviction_outcome::EvictionOutcome;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::fx_eviction::FxEviction;
use crate::a::reader_id::ReaderId;
use crate::b::region_handle::RegionHandle;
use crate::h::table_guard::TableGuard;
use crate::g::table_swap::TableSwap;
use crate::c::table_swap_error::TableSwapError;
use crate::c::track_spec::TrackSpec;
use crate::a::tier_eviction::TierEviction::Ram;
use std::mem::drop;

#[test]
fn reclaim_respects_min_reader_epoch_of_active_readers() {
    let fx = FxEviction::new();
    let spec = fx.add(1, Ram, 10, 1.0, 0);
    let reader = fx.swap.register_reader();
    let guard = fx.swap.acquire(reader).unwrap();
    let held = guard.epoch();
    fx.ev.evict_idle(Ram, fx.at(1000));
    assert_eq!(fx.swap.min_reader_epoch(), held);
    assert_eq!(fx.reclaim_all(), 0);
    assert!(fx.is_live(& spec.region));
    drop(guard);
    assert_eq!(fx.reclaim_all(), 0);
    fx.swap.set_quiescent(reader, true).unwrap();
    assert_eq!(fx.reclaim_all(), 1);
    assert!(! fx.is_live(& spec.region));
}
