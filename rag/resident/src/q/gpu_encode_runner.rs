use crate::a::d_type_d::DTypeD;
use crate::h::encoder_profiles::EncoderProfiles;
use crate::p::gpu_subengine::GpuSubengine;
use crate::h::gpu_workspace::GpuWorkspace;
use crate::a::model_id::ModelId;
use crate::e::pending_encode::PendingEncode;
use crate::n::step_closer::StepCloser;
use crate::a::task_id::TaskId;
use std::collections::HashMap;
use std::option::Option;
use std::sync::Arc;
use std::sync::Mutex;
use std::vec::Vec;

/// Runner of the GPU encoder resource: Embedding batches are encoded, pooled and normalized on
/// the device; Pooling and L2Normalization act on the already pooled rows. Outputs of steps with
/// `materialize == false` stay in the workspace.
pub(crate) struct GpuEncodeRunner {
    pub(crate) sub: Arc<GpuSubengine>,
    pub(crate) closer: StepCloser,
    /// Encoder registrations of the sub-engine per compute dtype; the first is the fallback.
    pub(crate) encoders: Vec<(DTypeD, ModelId)>,
    pub(crate) profiles: Option<EncoderProfiles>,
    /// Row width for Pooling and L2Normalization steps without one.
    pub(crate) dimension: usize,
    /// Launched Embedding batches by the task of their seed step.
    pub(crate) pending: Mutex<HashMap<TaskId, PendingEncode>>,
    /// Without a workspace every output is materialized.
    pub(crate) workspace: Option<Arc<GpuWorkspace>>,
}
