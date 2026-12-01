use crate::b::region_handle::RegionHandle;
use crate::d::tensor_ref::TensorRef;
use std::clone::Clone;

/// Finished result in VRAM: reference plus byte access.
#[derive(Clone, Debug)]
pub(crate) struct DeviceResult {
    pub(crate) handle: RegionHandle,
    pub(crate) tensor: TensorRef,
}
