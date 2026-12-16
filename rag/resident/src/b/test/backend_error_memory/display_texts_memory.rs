use crate::b::backend_error_memory::BackendErrorMemory::Transfer;
use crate::b::backend_error_memory::BackendErrorMemory;
use crate::a::transfer_direction::TransferDirection;
use std::convert::Into;
use std::string::ToString;

#[test]
fn display_textsMemory() {
    assert_eq!(BackendErrorMemory::AllocationFailed.to_string(), "Allokation fehlgeschlagen");
    assert_eq!(BackendErrorMemory::StaleRegion.to_string(), "stale Region");
    assert_eq!(
        BackendErrorMemory::DeviceMemoryUnavailable("no context".into()).to_string(),
        "Device-Speicher nicht verfügbar: no context"
    );
    let t = Transfer {
        direction: TransferDirection::H2D,
        reason: "size mismatch".into(),
    };
    let text = t.to_string();
    assert!(text.contains("H2D") && text.contains("size mismatch"));
}
