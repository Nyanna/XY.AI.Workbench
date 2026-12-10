use crate::b::load_meter::LoadMeter;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::a::impl_gpu_lane_resource_new::a::impl_load_meter_new::impl_load_meter_new::tests::meter::meter;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::a::impl_gpu_lane_resource_new::a::impl_load_meter_new::impl_load_meter_new::tests::secs::secs;
use std::thread;
use std::time::Duration;

#[test]
fn no_decay_without_records() {
    let m = meter();
    m.record(50, secs(1));
    thread::sleep(Duration::from_millis(5));
    assert_eq!(m.throughput(), 50.0);
}
