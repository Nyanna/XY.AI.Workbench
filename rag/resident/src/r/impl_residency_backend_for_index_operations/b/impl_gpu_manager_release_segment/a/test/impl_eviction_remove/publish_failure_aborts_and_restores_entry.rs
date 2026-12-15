use crate::e::abort::Abort;
use crate::d::abort_cause::AbortCause;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::counting_sink::CountingSink;
use crate::a::evict_key::EvictKey;
use crate::i::eviction::Eviction;
use crate::b::eviction_decision::EvictionDecision;
use crate::f::eviction_outcome::EvictionOutcome;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::fx_eviction::FxEviction;
use crate::h::mapping_store::MappingStore;
use crate::b::region_handle::RegionHandle;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::sink_error_const::SINK_ERROR;
use crate::e::state_eviction::StateEviction;
use crate::g::table_swap::TableSwap;
use crate::c::table_swap_error::TableSwapError;
use crate::a::tier_eviction::TierEviction;
use crate::c::track_spec::TrackSpec;
use crate::d::tracked::Tracked;
use crate::a::lock::lock;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::victims::victims;
use std::ops::Index;
use std::option::Option::Some;
use std::string::ToString;

#[test]
fn publish_failure_aborts_and_restores_entry() {
    let fx = FxEviction::new();
    fx.add(1, Ram, 100, 10.0, 0);
    for s in 1..=2 {
        fx.ev.touch(EvictKey(1), fx.at(s));
    }
    let spec = fx.add(2, Ram, 50, 1.0, 0);
    let hits = fx.ev.hits(EvictKey(1));
    let priority = fx.ev.priority(EvictKey(1));
    let last_used = lock(&fx.ev.state).entries.get(&EvictKey(1)).unwrap().last_used;
    let table_epoch = fx.swap.published_epoch();
    let map_epoch = fx.store.epoch();
    fx.sink.fail_after(0);
    let out = fx.ev.evict_idle(Ram, fx.at(1000));
    assert!(out.decisions.is_empty());
    assert!(out.skipped.is_empty());
    assert_eq!(
        out.aborted, Some(Abort { key : EvictKey(1), cause :
        AbortCause::Table(TableSwapError::Write(SINK_ERROR.to_string())), })
    );
    assert!(fx.ev.contains(EvictKey(1)));
    assert!(fx.ev.contains(EvictKey(2)));
    assert_eq!(fx.ev.hits(EvictKey(1)), hits);
    assert_eq!(fx.ev.priority(EvictKey(1)), priority);
    assert_eq!(
        lock(& fx.ev.state).entries.get(& EvictKey(1)).unwrap().last_used, last_used
    );
    assert_eq!(fx.ev.bytes(TierEviction::Ram), 150);
    assert_eq!(fx.ev.deferred_bytes(TierEviction::Ram), 0);
    assert_eq!(fx.swap.published_epoch(), table_epoch);
    assert_eq!(fx.store.epoch(), map_epoch);
    assert!(fx.in_table(& spec.region));
    assert!(fx.in_map(1));
    assert!(fx.in_map(2));
    fx.sink.recover();
    let again = fx.ev.evict_idle(Ram, fx.at(1000));
    assert_eq!(victims(& again), vec![1, 2]);
    assert_eq!(again.decisions[0].hits, 3);
}
