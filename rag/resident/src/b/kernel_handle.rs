use crate::a::cpu_score_kernel::CpuScoreKernel;
use std::sync::Arc;

pub(crate) struct KernelHandle(pub(crate) Arc<dyn CpuScoreKernel>);
