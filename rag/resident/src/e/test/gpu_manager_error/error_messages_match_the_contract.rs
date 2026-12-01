use crate::e::gpu_manager_error::GpuManagerError;
use std::convert::Into;
use std::string::ToString;

#[test]
fn error_messages_match_the_contract() {
    assert_eq!(
        GpuManagerError::InvalidConfig("x".into()).to_string(),
        "ungültige GPU-Manager-Konfiguration: x"
    );
    assert_eq!(
        GpuManagerError::Index("down".into()).to_string(),
        "Index nicht verfügbar: down"
    );
    assert_eq!(GpuManagerError::UnknownSegment(7).to_string(), "unknown segment 7");
}
