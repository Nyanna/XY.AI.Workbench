use crate::e::abort::Abort;
use crate::a::evict_key::EvictKey;
use crate::a::evict_reason::EvictReason;
use crate::i::eviction::Eviction;
use crate::f::eviction_outcome::EvictionOutcome;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::fx_eviction::FxEviction;
use crate::c::track_spec::TrackSpec;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::reasons::reasons;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::victims::victims;
use crate::a::tier_eviction::TierEviction::Ram;
use crate::a::tier_eviction::TierEviction::Vram;

#[test]
fn tick_runs_idle_then_pressure_for_vram_then_ram() {
    let fx = FxEviction::new();
    fx.add(1, Vram, 50, 1.0, 0);
    fx.add(2, Vram, 950, 1.0, 650);
    fx.add(3, Ram, 100, 1.0, 0);
    fx.add(4, Ram, 1000, 1.0, 699);
    let out = fx.ev.tick(fx.at(700));
    assert_eq!(victims(& out), vec![1, 2, 3, 4]);
    assert_eq!(
        reasons(& out), vec![EvictReason::Idle, EvictReason::Pressure, EvictReason::Idle,
        EvictReason::Pressure]
    );
    assert!(out.aborted.is_none());
    assert!(out.skipped.is_empty());
}
