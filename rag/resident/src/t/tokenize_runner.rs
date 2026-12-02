use crate::j::cpu_subengine::CpuSubengine;
use crate::t::cpu_step_closer::CpuStepCloser;
use std::sync::Arc;

/// Runner of a `tok:<model>` resource: Tokenization.
pub(crate) struct TokenizeRunner {
    pub(crate) sub: Arc<CpuSubengine>,
    pub(crate) closer: CpuStepCloser,
}
