use crate::b::cpu_kernel_key::CpuKernelKey;
use crate::a::cpu_score_kernel::CpuScoreKernel;
use crate::a::d_type_d::DTypeD;
use crate::b::live_kernel::LiveKernel;
use std::collections::HashMap;
use std::default::Default;
use std::sync::Arc;

#[derive(Default)]
pub(crate) struct KernelState {
    pub(crate) defined: HashMap<CpuKernelKey, Arc<dyn CpuScoreKernel>>,
    pub(crate) live: HashMap<CpuKernelKey, LiveKernel>,
}
