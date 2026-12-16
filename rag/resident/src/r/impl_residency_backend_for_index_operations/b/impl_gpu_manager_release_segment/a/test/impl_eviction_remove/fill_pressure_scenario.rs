use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::fx_eviction::FxEviction;
use crate::c::track_spec::TrackSpec;
use crate::a::tier_eviction::TierEviction::Vram;

pub(crate) fn fill_pressure_scenario(fx: &FxEviction) {
    for i in 1..=9u64 {
        fx.add(i, Vram, 100, (i * 10) as f64, 0);
    }
}
