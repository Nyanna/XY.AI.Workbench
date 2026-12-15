use crate::a::device_handle::DeviceHandle;
use crate::b::load_meter::LoadMeter;
use crate::a::resource_kind::ResourceKind;
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::a::impl_gpu_lane_resource_new::a::impl_load_meter_new::impl_load_meter_new::tests::secs::secs;
use crate::a::device_handle::DeviceHandle::CpuHandle;
use crate::a::resource_kind::ResourceKind::Scorer;

#[test]
fn alpha_is_clamped() {
    let k = Scorer;
    let d = CpuHandle;
    let hi = LoadMeter::with_alpha(k, d, 1, 5.0);
    hi.record(10, secs(1));
    hi.record(30, secs(1));
    assert_eq!(hi.throughput(), 30.0);
    let lo = LoadMeter::with_alpha(k, d, 1, -1.0);
    lo.record(100, secs(1));
    lo.record(0, secs(1));
    assert!((lo.throughput() - 99.0).abs() < 1e-9);
    let nan = LoadMeter::with_alpha(k, d, 1, f64::NAN);
    nan.record(100, secs(1));
    nan.record(200, secs(1));
    assert!((nan.throughput() - 120.0).abs() < 1e-9);
    let inf = LoadMeter::with_alpha(k, d, 1, f64::INFINITY);
    inf.record(10, secs(1));
    inf.record(30, secs(1));
    assert_eq!(inf.throughput(), 30.0);
}
