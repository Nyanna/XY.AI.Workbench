use crate::b::load_meter::LoadMeter;
#[cfg(test)]
use crate::i::impl_lane_resource_new::a::impl_load_meter_new::impl_load_meter_new::tests::meter::meter;
#[cfg(test)]
use crate::i::impl_lane_resource_new::a::impl_load_meter_new::impl_load_meter_new::tests::secs::secs;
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
