use crate::b::backend_error_memory::BackendErrorMemory;
use crate::a::device_handle::DeviceHandle;
use crate::e::device_transfer_error::DeviceTransferError;
use crate::b::event_error::EventError;
use crate::a::sink_error::SinkError;
use crate::d::staging_error::StagingError;
use crate::a::transfer_direction::TransferDirection;
use crate::c::transfer_error::TransferError;
use std::clone::Clone;
use std::convert::Into;
use std::string::ToString;
use crate::a::device_handle::DeviceHandle::GpuHandle;

#[test]
fn error_display_textsDevice() {
    assert_eq!(
        DeviceTransferError::GatherNoProgress.to_string(), "Gather ohne Fortschritt"
    );
    assert_eq!(DeviceTransferError::ArenaExhausted.to_string(), "Arena erschöpft");
    assert_eq!(
        DeviceTransferError::InvalidConfig.to_string(), "invalid transfer config"
    );
    assert_eq!(
        DeviceTransferError::Sink(SinkError("full".into())).to_string(),
        "sink rejected segment: full"
    );
    assert_eq!(
        DeviceTransferError::Backend(BackendErrorMemory::StaleRegion).to_string(),
        BackendErrorMemory::StaleRegion.to_string()
    );
    assert_eq!(
        DeviceTransferError::Staging(StagingError::Exhausted).to_string(),
        StagingError::Exhausted.to_string()
    );
    let transfer = TransferError {
        direction: TransferDirection::H2D,
        cause: EventError {
            device: GpuHandle(0),
            cause: "cancelled".into(),
        },
    };
    assert_eq!(
        DeviceTransferError::Transfer(transfer.clone()).to_string(), transfer.to_string()
    );
}
