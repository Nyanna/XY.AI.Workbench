use crate::a::cpu_score_kernel::CpuScoreKernel;
use std::sync::Arc;
use std::time::Instant;

pub(crate) struct LiveKernel {
    pub(crate) handle: Arc<dyn CpuScoreKernel>,
    pub(crate) last_used: Instant,
}
