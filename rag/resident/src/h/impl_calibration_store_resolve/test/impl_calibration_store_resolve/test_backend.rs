#[cfg(test)]
use crate::h::impl_calibration_store_resolve::impl_calibration_store_resolve::tests::gate_calibration::GateCalibration;
use std::default::Default;
use std::option::Option;
use std::sync::Arc;

#[derive(Default)]
pub(crate) struct TestBackend {
    pub(crate) gate: Option<Arc<GateCalibration>>,
    pub(crate) fail: bool,
    pub(crate) panic: bool,
}
