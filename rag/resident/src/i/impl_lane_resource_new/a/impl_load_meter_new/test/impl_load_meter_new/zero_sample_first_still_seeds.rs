use crate::b::load_meter::LoadMeter;
#[cfg(test)]
use crate::i::impl_lane_resource_new::a::impl_load_meter_new::impl_load_meter_new::tests::meter::meter;
#[cfg(test)]
use crate::i::impl_lane_resource_new::a::impl_load_meter_new::impl_load_meter_new::tests::secs::secs;

#[test]
fn zero_sample_first_still_seeds() {
    let m = meter();
    m.record(0, secs(1));
    m.record(100, secs(1));
    assert!((m.throughput() - 20.0).abs() < 1e-9);
}
