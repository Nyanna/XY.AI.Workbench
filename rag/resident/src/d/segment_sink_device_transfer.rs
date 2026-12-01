use crate::c::loaded_segment_device_transfer::LoadedSegmentDeviceTransfer;
use crate::a::sink_error::SinkError;
use std::marker::Send;
use std::marker::Sync;
use std::result::Result;

/// Replaceable receiver of loaded segments. Called from the blocking pool.
pub(crate) trait SegmentSinkDeviceTransfer: Send + Sync {
    /// Takes ownership of segment and region. On `Err` the region stays with the module, which
    /// frees it.
    fn accept(&self, segment: LoadedSegmentDeviceTransfer) -> Result<(), SinkError>;
}
