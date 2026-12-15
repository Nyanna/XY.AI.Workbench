use crate::d::calibration_backend::CalibrationBackend;
use crate::c::combination::Combination;
use crate::h::impl_calibration_store_resolve::a::impl_combination_from_values::tests::mock_backend_calibration::MockBackendCalibration;
use crate::a::probe_error::ProbeError;
use std::cmp::PartialEq;
use std::convert::Into;
use std::option::Option::Some;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::time::Duration;
use crate::a::probe_error::ProbeError::Fatal;
use crate::a::probe_error::ProbeError::Unavailable;

impl CalibrationBackend for MockBackendCalibration {
    fn deviation(&self, c: &Combination, _: &[usize]) -> Result<f64, ProbeError> {
        if self.fatal_on.as_ref() == Some(c) {
            return Err(Fatal("boom".into()));
        }
        Ok(self.table.get(c).map_or(0.0, |e| e.0))
    }

    fn time(
        &self,
        c: &Combination,
        _: &[usize],
        _: Duration,
        _: Duration,
    ) -> Result<Duration, ProbeError> {
        if self.unavailable_time {
            return Err(Unavailable);
        }
        Ok(Duration::from_micros(self.table.get(c).map_or(100, |e| e.1)))
    }
}
