#[cfg(test)]
use crate::h::impl_calibration_store_resolve::impl_calibration_store_resolve::tests::gate_calibration::GateCalibration;
use crate::a::lock::lock;
use std::ops::DerefMut;

impl GateCalibration {
    pub(crate) fn release(&self) {
        *lock(&self.open) = true;
        self.cv.notify_all();
    }
}
