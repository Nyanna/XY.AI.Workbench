use crate::j::cpu_subengine::CpuSubengine;
use crate::h::encoder_profiles::EncoderProfiles;
use crate::n::step_closer::StepCloser;
use std::option::Option;
use std::sync::Arc;

/// Runner of an `enc:<model>` resource: Embedding (batched), Pooling, L2Normalization.
pub(crate) struct EncodeRunner {
    pub(crate) sub: Arc<CpuSubengine>,
    pub(crate) closer: StepCloser,
    /// Row width of the model's vectors.
    pub(crate) dimension: usize,
    pub(crate) profiles: Option<EncoderProfiles>,
}
