use crate::b::load_meter::LoadMeter;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::a::impl_gpu_lane_resource_new::a::impl_load_meter_new::impl_load_meter_new::tests::meter::meter;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::a::impl_gpu_lane_resource_new::a::impl_load_meter_new::impl_load_meter_new::tests::secs::secs;
use std::time::Duration;

#[test]
fn zero_elapsed_is_ignored() {
    let m = meter();
    m.record(100, Duration::ZERO);
    assert_eq!(m.throughput(), 0.0);
    m.record(10, secs(1));
    m.record(100, Duration::ZERO);
    assert_eq!(m.throughput(), 10.0);
}
