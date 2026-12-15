use crate::d::background_pool::BackgroundPool;
use crate::d::calibration_backend::CalibrationBackend;
use crate::c::calibration_config::CalibrationConfig;
use crate::a::calibration_error::CalibrationError;
use crate::f::calibration_report::CalibrationReport;
use crate::c::capability_set::CapabilitySet;
use crate::c::cpu_error::CpuError;
use crate::j::cpu_subengine::CpuSubengine;
use crate::d::job_future::JobFuture;
use crate::c::model_descriptor::ModelDescriptor;
use crate::a::pool_error::PoolError;
use crate::a::target_calibration::TargetCalibration;
use crate::g::run_calibration::run_calibration::run_calibration;
use std::clone::Clone;
use std::convert::AsRef;
use std::result::Result;
use std::sync::Arc;
use crate::c::cpu_error::CpuError::Pool;

impl CpuSubengine {
    /// Starts calibration on the low-priority pool. Does not block and applies nothing.
    pub(crate) fn calibrate(
        &self,
        model: Arc<ModelDescriptor>,
        backend: Arc<dyn CalibrationBackend>,
        config: CalibrationConfig,
    ) -> Result<JobFuture<Result<CalibrationReport, CalibrationError>>, CpuError> {
        let subengine = self.name.clone();
        let capabilities = self.own_capabilities.clone();
        self.calibration
            .submit(move || {
                let target = TargetCalibration {
                    subengine,
                    model_id: model.model_id.clone(),
                };
                run_calibration(target, &capabilities, &model, backend.as_ref(), &config)
            })
            .map_err(Pool)
    }
}
