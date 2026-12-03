use crate::a::lib_tensor::LibTensor;
use crate::d::lease_resource::LeaseResource;
use crate::d::loaded_encoder::LoadedEncoder;
use std::vec::Vec;
use crate::t::staged_outputs::StagedOutputs;
/// Device results of a launched Embedding batch, kept until its lane event completed.
pub(crate) struct PendingEncode {
    /// Pooled rows of every token batch with the batch's row positions.
    pub(crate) groups: Vec<(Vec<u32>, LibTensor)>,
    /// Keeps the encoder resident while its results are in flight.
    pub(crate) lease: LeaseResource<LoadedEncoder>,
    /// Workspace regions of the tasks that keep their output on the device.
    pub(crate) staged: StagedOutputs,
}
