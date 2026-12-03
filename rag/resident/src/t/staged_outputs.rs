use crate::a::lib_tensor::LibTensor;
use crate::b::region_handle::RegionHandle;
use std::option::Option;
use std::vec::Vec;

/// Device outputs of an Embedding batch staged in the workspace: `regions[i]` belongs to task `i`
/// and is `None` for tasks that materialize; `ordered` keeps the copy source alive.
pub(crate) struct StagedOutputs {
    pub(crate) regions: Vec<Option<RegionHandle>>,
    pub(crate) ordered: Option<LibTensor>,
}
