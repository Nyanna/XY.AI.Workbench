use crate::b::axis_capability::AxisCapability;
use crate::h::impl_calibration_store_resolve::c::impl_calibration_store_request_calibration::a::calibrate_record::a::record_from_report::a::measurement::Measurement;
use crate::a::name::Name;
use crate::b::value_capability::ValueCapability;
use std::collections::BTreeMap;
use std::convert::From;

pub(crate) fn m(prec: &str, time: f64, deviation: f64) -> Measurement {
    let mut config = BTreeMap::new();
    config.insert(AxisCapability::from("operands"), ValueCapability::from(prec));
    Measurement { config, time, deviation }
}
