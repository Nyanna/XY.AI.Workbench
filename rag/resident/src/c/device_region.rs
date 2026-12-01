use crate::b::device_state::DeviceState;
use std::sync::Arc;

/// A device arena in VRAM. Dropping it frees the memory.
pub(crate) struct DeviceRegion {
    pub(crate) state: Arc<DeviceState>,
    pub(crate) dev: u64,
    pub(crate) len: usize,
}
