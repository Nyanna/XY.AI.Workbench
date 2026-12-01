use crate::e::loaded_weights::LoadedWeights;
use crate::b::region_handle::RegionHandle;
use crate::h::reserved_vram::ReservedVram;
use std::option::Option;
use std::sync::Arc;

/// Weights of one model in the Weights arena. Dropping the last `Arc` frees the extent.
/// Whoever uses the tensors on the device keeps the `Arc` until its events are complete.
pub(crate) struct WeightSet {
    pub(crate) weights: LoadedWeights,
    pub(crate) extent: Option<RegionHandle>,
    pub(crate) bytes: u64,
    pub(crate) owner: Option<Arc<ReservedVram>>,
}
