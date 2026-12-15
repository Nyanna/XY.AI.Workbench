use crate::a::cpu_score_kernel::CpuScoreKernel;
use std::sync::Arc;
use std::vec::Vec;

pub(crate) struct CpuScoringMeasure {
    pub(crate) kernels: [Arc<dyn CpuScoreKernel>; 2],
    pub(crate) queries: [Vec<f32>; 3],
    pub(crate) rows: Vec<f32>,
}
