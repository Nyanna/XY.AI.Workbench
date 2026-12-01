use crate::b::load_meter::LoadMeter;
use crate::b::load_report::LoadReport;
use crate::c::load_reporting::LoadReporting;
#[cfg(test)]
use crate::i::impl_lane_resource_new::a::impl_load_meter_new::impl_load_meter_new::tests::meter::meter;
use std::time::Duration;

#[test]
fn extreme_inputs_stay_finite() {
    let m = meter();
    m.record(usize::MAX, Duration::from_nanos(1));
    assert!(m.throughput().is_finite() && m.throughput() > 0.0);
    m.record(usize::MAX, Duration::MAX);
    m.record(0, Duration::MAX);
    m.record(usize::MAX, Duration::from_nanos(1));
    let t = m.report().throughput;
    assert!(t.is_finite() && t >= 0.0);
}
