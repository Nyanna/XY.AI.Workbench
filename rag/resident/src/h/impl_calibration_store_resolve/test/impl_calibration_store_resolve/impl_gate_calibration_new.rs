#[cfg(test)]
use crate::h::impl_calibration_store_resolve::impl_calibration_store_resolve::tests::gate_calibration::GateCalibration;
use std::sync::Arc;
use std::sync::Condvar;
use std::sync::Mutex;

impl GateCalibration {
    pub(crate) fn new() -> Arc<GateCalibration> {
        Arc::new(GateCalibration {
            open: Mutex::new(false),
            cv: Condvar::new(),
        })
    }
}
