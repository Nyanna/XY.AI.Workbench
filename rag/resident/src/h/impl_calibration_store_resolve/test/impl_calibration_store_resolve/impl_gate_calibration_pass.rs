#[cfg(test)]
use crate::h::impl_calibration_store_resolve::impl_calibration_store_resolve::tests::gate_calibration::GateCalibration;
use crate::a::lock::lock;
use std::time::Duration;

impl GateCalibration {
    pub(crate) fn pass(&self) {
        let g = lock(&self.open);
        let _ = self.cv.wait_timeout_while(g, Duration::from_secs(30), |o| !*o);
    }
}
