use crate::d::lease_resource::LeaseResource;
use crate::a::lib_tensor::LibTensor;
use crate::d::loaded_encoder::LoadedEncoder;
use crate::c::staged_outputs::StagedOutputs;
use std::vec::Vec;

/// Device results of a launched Embedding batch, kept until its lane event completed.
pub(crate) struct PendingEncode {
    /// Pooled rows of every token batch with the batch's row positions.
    pub(crate) groups: Vec<(Vec<u32>, LibTensor)>,
    /// Keeps the encoder resident while its results are in flight.
    pub(crate) leases: Vec<LeaseResource<LoadedEncoder>>,
    /// Workspace regions of the tasks that keep their output on the device.
    pub(crate) staged: StagedOutputs,
}
