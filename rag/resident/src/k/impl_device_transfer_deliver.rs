use crate::i::device_transfer::DeviceTransfer;
use crate::e::device_transfer_error::DeviceTransferError;
use crate::c::loaded_segment_device_transfer::LoadedSegmentDeviceTransfer;
use crate::b::region_handle::RegionHandle;
use crate::d::segment_sink_device_transfer::SegmentSinkDeviceTransfer;
use crate::a::sink_error::SinkError;
use crate::e::device_transfer_error::DeviceTransferError::Sink;
use std::result::Result;

impl DeviceTransfer {
    pub(crate) fn deliver(&self, segment: LoadedSegmentDeviceTransfer) -> Result<(), DeviceTransferError> {
        let region = segment.region;
        self.sink
            .accept(segment)
            .map_err(|e| {
                self.free_region(&region);
                Sink(e)
            })
    }
}
