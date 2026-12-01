use crate::c::combination::Combination;
use crate::b::hooks::Hooks;
use crate::e::measure_error::MeasureError;
use crate::f::impl_measurement_result_from_samples::b::measurement_result::MeasurementResult;
use crate::a::pending_flag::PendingFlag;
use std::marker::Send;
use std::marker::Sync;

#[test]
fn types_are_send_syncMeasurement() {
    fn assert_send_sync<T: Send + Sync>() {}
    assert_send_sync::<Combination>();
    assert_send_sync::<MeasurementResult>();
    assert_send_sync::<MeasureError>();
    assert_send_sync::<Hooks>();
    assert_send_sync::<PendingFlag>();
}
