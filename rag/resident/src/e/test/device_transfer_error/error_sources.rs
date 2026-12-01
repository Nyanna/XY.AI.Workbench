use crate::e::device_transfer_error::DeviceTransferError;
use crate::a::sink_error::SinkError;
use crate::d::staging_error::StagingError;
use std::error::Error;
use std::string::String;

#[test]
fn error_sources() {
    use std::error::Error;
    assert!(DeviceTransferError::GatherNoProgress.source().is_none());
    assert!(DeviceTransferError::Sink(SinkError(String::new())).source().is_some());
    assert!(DeviceTransferError::Staging(StagingError::InvalidSlot).source().is_some());
}
