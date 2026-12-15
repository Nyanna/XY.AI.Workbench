use crate::f::active_calibration::ActiveCalibration;
use crate::g::resource_calibration::ResourceCalibration;
use std::clone::Clone;
use std::result::Result;
use std::string::String;
use std::string::ToString;

impl ResourceCalibration {
    pub(crate) fn ready(&self) -> Result<&ActiveCalibration, String> {
        self.active
            .get()
            .ok_or_else(|| "the resource has not been calibrated".to_string())?
            .as_ref()
            .map_err(Clone::clone)
    }
}

#[cfg(test)]
#[path = "test/impl_resource_calibration_ready.rs"]
mod tests;
