use crate::f::active_calibration::ActiveCalibration;
use crate::a::compensated::COMPENSATED;
use crate::c::calibration_config::CalibrationConfig;
use crate::e::calibration_record::CalibrationRecord;
use crate::e::calibration_request::CalibrationRequest;
use crate::c::capability_set::CapabilitySet;
use crate::d::cpu_kernel_register::CpuKernelRegister;
use crate::h::cpu_scoring_calibration::CpuScoringCalibration;
use crate::b::cpu_scoring_measure::CpuScoringMeasure;
use crate::a::fp32::FP32;
use crate::a::fingerprint::Fingerprint;
use crate::a::kernel::KERNEL;
use crate::a::max_deviation_cpu::MAX_DEVIATIONCpu;
use crate::g::measure_backend::MeasureBackend;
use crate::c::model_descriptor::ModelDescriptor;
use crate::b::persist_error::PersistError;
use crate::g::resource_calibration::ResourceCalibration;
use crate::h::calibrate_record::calibrate_record::calibrate_record;
use std::clone::Clone;
use std::default::Default;
use std::ops::Deref;
use std::option::Option::Some;
use std::result::Result::Ok;
use std::result::Result;
use std::string::String;
use std::sync::Arc;
use std::time::Duration;

impl CpuScoringCalibration {
    pub(crate) fn activate(&self) -> Result<(), String> {
        self.state
            .activate(|fingerprint| {
                let mut capabilities = CapabilitySet::new();
                capabilities.add(KERNEL, FP32);
                capabilities.add(KERNEL, COMPENSATED);
                let measure = CpuScoringMeasure::new(
                    self.model.dimension,
                    &self.kernels,
                )?;
                let config = CalibrationConfig {
                    max_deviation: MAX_DEVIATIONCpu,
                    full_product: true,
                    time_window: Duration::from_millis(2),
                    max_attempts: 5,
                    max_duration: Some(Duration::from_millis(100)),
                    total_budget: Some(Duration::from_millis(500)),
                    ..CalibrationConfig::default()
                };
                let request = CalibrationRequest {
                    fingerprint: fingerprint.clone(),
                    model: (*self.model).clone(),
                    capabilities,
                    backend: Arc::new(MeasureBackend::new(Arc::new(measure))),
                    config,
                };
                calibrate_record(&request)
                    .map_err(|error| format!("CPU cosine calibration: {error}"))
            })?;
        Ok(())
    }
}
