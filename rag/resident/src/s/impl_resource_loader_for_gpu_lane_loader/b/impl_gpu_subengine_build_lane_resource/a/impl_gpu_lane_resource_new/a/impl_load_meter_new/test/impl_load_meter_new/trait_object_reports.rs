use crate::b::load_meter::LoadMeter;
use crate::b::load_report::LoadReport;
use crate::c::load_reporting::LoadReporting;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::a::impl_gpu_lane_resource_new::a::impl_load_meter_new::impl_load_meter_new::tests::meter::meter;
use std::sync::Arc;

#[test]
fn trait_object_reports() {
    let m: Arc<dyn LoadReporting> = Arc::new(meter());
    assert_eq!(m.report().capacity, 8);
}
