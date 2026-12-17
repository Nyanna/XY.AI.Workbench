use crate::a::compensated::COMPENSATED;
use crate::a::cosine_kernel::CosineKernel;
use crate::d::cpu_kernel_register::CpuKernelRegister;
use crate::h::cpu_scoring_calibration::CpuScoringCalibration;
use crate::a::d_type_d::DTypeD;
use crate::a::fp32::FP32;
use crate::a::fingerprint::Fingerprint;
use crate::a::kernel_error::KernelError;
use crate::a::max_deviation_cpu::MAX_DEVIATIONCpu;
use crate::c::model_descriptor::ModelDescriptor;
use crate::c::precision_profile::PrecisionProfile;
use crate::a::profile_selector::ProfileSelector;
use crate::a::rows_cpu::ROWSCpu;
use crate::g::resource_calibration::ResourceCalibration;
use crate::d::kernel_name::kernel_name;
use crate::d::model_revision::model_revision;
use std::borrow::ToOwned;
use std::fs::read_to_string;
use std::iter::Iterator;
use std::option::Option::None;
use std::path::PathBuf;
use std::result::Result::Ok;
use std::result::Result;
use std::string::String;
use std::string::ToString;
use std::sync::Arc;

impl CpuScoringCalibration {
    pub(crate) fn new(
        directory: PathBuf,
        model: Arc<ModelDescriptor>,
        kernels: Arc<CpuKernelRegister>,
    ) -> Result<Self, String> {
        let mut fp = Fingerprint::detect(
            "cpu",
            &model.model_id,
            env!("CARGO_PKG_VERSION"),
            None,
        );
        let cpu = read_to_string("/proc/cpuinfo")
            .ok()
            .and_then(|text| {
                text.lines()
                    .find(|line| line.starts_with("model name"))
                    .map(str::to_owned)
            })
            .ok_or_else(|| {
                "cannot identify the CPU for scoring calibration".to_string()
            })?;
        fp.execution = format!(
            "resident-cosine-per-row-v2;{cpu};dim={};max_seq={};layout={:?};rows={ROWSCpu};error={MAX_DEVIATIONCpu}",
            model.dimension, model.max_seq_len, model.storage_dtype,
        );
        fp.model_revision = model_revision(&model)?;
        for (name, wide) in [(FP32, false), (COMPENSATED, true)] {
            kernels
                .register(name, DTypeD::F32, Arc::new(CosineKernel { wide }))
                .map_err(|error| format!("registering {name}: {error:?}"))?;
        }
        let state = ResourceCalibration::new(
            directory,
            fp,
            true,
            |p| kernel_name(p).is_some(),
        );
        Ok(Self {
            state,
            kernels,
            model,
            selector: ProfileSelector::new(),
        })
    }
}

#[cfg(test)]
#[path = "test/impl_cpu_scoring_calibration_new.rs"]
mod tests;
