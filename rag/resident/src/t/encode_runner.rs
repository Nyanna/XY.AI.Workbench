use crate::j::cpu_subengine::CpuSubengine;
use crate::t::cpu_step_closer::CpuStepCloser;
use std::sync::Arc;

/// Runner of an `enc:<model>` resource: Embedding (batched), Pooling, L2Normalization.
pub(crate) struct EncodeRunner {
    pub(crate) sub: Arc<CpuSubengine>,
    pub(crate) closer: CpuStepCloser,
    /// Row width of the model's vectors.
    pub(crate) dimension: usize,
}
