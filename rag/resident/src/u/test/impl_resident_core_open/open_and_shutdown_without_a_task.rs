use crate::t::device_selection::DeviceSelection;
use crate::t::resident_fixtures::core_config::core_config;
use crate::u::resident_core::ResidentCore;
use std::fs;

#[test]
fn open_and_shutdown_without_a_task() {
    let config = core_config("core-idle", DeviceSelection::CpuOnly);
    let core = ResidentCore::open(&config).unwrap_or_else(|e| panic!("open failed: {e}"));
    assert_eq!(core.indexes.len(), 1);
    assert!(core.stats().ops.is_empty());
    assert!(core.shutdown().is_ok());
    let _ = fs::remove_dir_all(&config.index_dir);
}
