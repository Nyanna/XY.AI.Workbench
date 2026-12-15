use crate::b::backend_error_memory::BackendErrorMemory;
use crate::a::transfer_direction::TransferDirection;
use std::convert::Into;
use std::string::ToString;
use crate::b::backend_error_memory::BackendErrorMemory::Transfer;

#[test]
fn error_display_textsGpu() {
    let e = Transfer {
        direction: TransferDirection::D2D,
        reason: "same arena".to_string(),
    };
    assert_eq!(e.to_string(), "transfer D2D failed: same arena");
    assert_eq!(BackendErrorMemory::StaleRegion.to_string(), "stale Region");
    assert_eq!(
        BackendErrorMemory::DeviceMemoryUnavailable("x".into()).to_string(),
        "Device-Speicher nicht verfügbar: x"
    );
}
