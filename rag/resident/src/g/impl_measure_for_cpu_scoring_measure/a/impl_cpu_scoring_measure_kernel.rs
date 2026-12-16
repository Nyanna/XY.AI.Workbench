use crate::a::compensated::COMPENSATED;
use crate::c::combination::Combination;
use crate::a::cpu_score_kernel::CpuScoreKernel;
use crate::b::cpu_scoring_measure::CpuScoringMeasure;
use crate::a::fp32::FP32;
use crate::a::kernel::KERNEL;
use crate::e::measure_error::MeasureError;
use crate::a::name::Name;
use crate::e::measure_error::MeasureError::Config;
use std::convert::AsRef;
use std::option::Option::Some;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::string::ToString;

impl CpuScoringMeasure {
    pub(crate) fn kernel(&self, combo: &Combination) -> Result<&dyn CpuScoreKernel, MeasureError> {
        match combo.values.get(KERNEL).map(|name| name.as_str()) {
            Some(FP32) => Ok(self.kernels[0].as_ref()),
            Some(COMPENSATED) => Ok(self.kernels[1].as_ref()),
            _ => {
                Err(Config("unsupported CPU scoring resource".to_string()))
            }
        }
    }
}
