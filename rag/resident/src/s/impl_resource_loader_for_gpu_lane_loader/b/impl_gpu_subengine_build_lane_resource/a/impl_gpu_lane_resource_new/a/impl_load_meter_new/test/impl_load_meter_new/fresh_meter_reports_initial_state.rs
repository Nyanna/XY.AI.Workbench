use crate::a::device_handle::DeviceHandle;
use crate::b::load_meter::LoadMeter;
use crate::b::load_report::LoadReport;
use crate::c::load_reporting::LoadReporting;
use crate::a::resource_kind::ResourceKind;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::a::impl_gpu_lane_resource_new::a::impl_load_meter_new::impl_load_meter_new::tests::meter::meter;

#[test]
fn fresh_meter_reports_initial_state() {
    let m = meter();
    let r = m.report();
    assert_eq!(r.kind, ResourceKind::Encoder);
    assert_eq!(r.device, DeviceHandle::Gpu(1));
    assert_eq!(r.capacity, 8);
    assert_eq!(r.throughput, 0.0);
    assert_eq!(m.kind(), ResourceKind::Encoder);
    assert_eq!(m.device(), DeviceHandle::Gpu(1));
}
