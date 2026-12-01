use crate::d::device_regions::DeviceRegions;
use crate::b::device_state::DeviceState;
use std::sync::Arc;

/// Writes into the `IndexSegments` arena and returns once the bytes are visible to the device.
pub(crate) struct SegmentSinkCuda {
    pub(crate) ordinal: u32,
    pub(crate) state: Arc<DeviceState>,
    pub(crate) regions: DeviceRegions,
}
