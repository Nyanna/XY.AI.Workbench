use crate::b::load_meter::LoadMeter;
use crate::b::load_report::LoadReport;
use crate::c::load_reporting::LoadReporting;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::a::impl_gpu_lane_resource_new::a::impl_load_meter_new::impl_load_meter_new::tests::meter::meter;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::a::impl_gpu_lane_resource_new::a::impl_load_meter_new::impl_load_meter_new::tests::secs::secs;

#[test]
fn capacity_is_replaced_and_untouched_by_record() {
    let m = meter();
    m.set_capacity(0);
    assert_eq!(m.capacity(), 0);
    m.record(100, secs(1));
    assert_eq!(m.capacity(), 0);
    m.set_capacity(42);
    assert_eq!(m.report().capacity, 42);
}
