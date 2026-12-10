use crate::b::load_meter::LoadMeter;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::a::impl_gpu_lane_resource_new::a::impl_load_meter_new::impl_load_meter_new::tests::meter::meter;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::a::impl_gpu_lane_resource_new::a::impl_load_meter_new::impl_load_meter_new::tests::secs::secs;

#[test]
fn zero_entries_is_valid_sample() {
    let m = meter();
    m.record(0, secs(1));
    assert_eq!(m.throughput(), 0.0);
    m.record(100, secs(1));
    assert_eq!(m.throughput(), 100.0 * 0.2 + 0.0);
    m.record(0, secs(1));
    assert!((m.throughput() - 16.0).abs() < 1e-9);
}
