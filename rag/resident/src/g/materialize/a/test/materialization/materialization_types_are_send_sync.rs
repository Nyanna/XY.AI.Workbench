use crate::e::device_result::DeviceResult;
use crate::g::materialize::a::materialization::Materialization;
use crate::c::materialize_error::MaterializeError;
use crate::f::materialized::Materialized;
use std::marker::Send;
use std::marker::Sync;

#[test]
fn materialization_types_are_send_sync() {
    fn check<T: Send + Sync>() {}
    check::<Materialization>();
    check::<DeviceResult>();
    check::<Materialized>();
    check::<MaterializeError>();
}
