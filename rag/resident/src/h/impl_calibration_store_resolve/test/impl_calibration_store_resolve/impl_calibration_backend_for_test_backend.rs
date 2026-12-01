use crate::d::calibration_backend::CalibrationBackend;
use crate::c::combination::Combination;
#[cfg(test)]
use crate::h::impl_calibration_store_resolve::impl_calibration_store_resolve::tests::gate_calibration::GateCalibration;
use crate::a::name::Name;
use crate::a::probe_error::ProbeError;
#[cfg(test)]
use crate::h::impl_calibration_store_resolve::impl_calibration_store_resolve::tests::test_backend::TestBackend;
use crate::c::batch_size_capability::batch_sizeCapability;
use std::cmp::PartialEq;
use std::convert::Into;
use std::option::Option::Some;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::time::Duration;

impl CalibrationBackend for TestBackend {
    fn deviation(&self, _: &Combination, _: &[usize]) -> Result<f64, ProbeError> {
        Ok(0.01)
    }

    fn time(
        &self,
        c: &Combination,
        _: &[usize],
        _: Duration,
        _: Duration,
    ) -> Result<Duration, ProbeError> {
        if self.panic {
            panic!("backend panic");
        }
        if self.fail {
            return Err(ProbeError::Fatal("boom".into()));
        }
        if let Some(g) = &self.gate {
            g.pass();
        }
        let fast = c.value(&crate::c::batch_size_capability::batch_sizeCapability()).map(|v| v.as_str()) == Some("8");
        Ok(Duration::from_micros(if fast { 100 } else { 200 }))
    }
}
