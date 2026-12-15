use crate::a::calibration_status::CalibrationStatus;
use crate::a::cpu_score_kernel::CpuScoreKernel;
use crate::a::precision::Precision;
use std::sync::Arc;

pub(crate) struct CpuScoringDispatch {
    pub(crate) kernel: Arc<dyn CpuScoreKernel>,
    pub(crate) name: &'static str,
    pub(crate) position: Precision,
    pub(crate) status: CalibrationStatus,
    pub(crate) eligible: usize,
}
