use crate::j::cpu_subengine::CpuSubengine;
use std::sync::Arc;
use crate::t::step_closer::StepCloser;
/// Runner of a `tok:<model>` resource: Tokenization.
pub(crate) struct TokenizeRunner {
    pub(crate) sub: Arc<CpuSubengine>,
    pub(crate) closer: StepCloser,
}
