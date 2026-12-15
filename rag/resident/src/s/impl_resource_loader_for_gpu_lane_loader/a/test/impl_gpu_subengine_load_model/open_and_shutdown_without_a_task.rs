use crate::a::device_class::DeviceClass;
use crate::a::device_selection::DeviceSelection;
use crate::r::impl_resident_stats::b::device_stats::DeviceStats;
use crate::g::index_store::IndexStore;
use crate::r::impl_resident_stats::a::op_class::OpClass;
use crate::b::resident_config::ResidentConfig;
use crate::p::resident_core::resident_core::ResidentCore;
use crate::a::resident_error::ResidentError;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::impl_gpu_subengine_load_model::tests::core_config::core_config;
use std::fs;
use crate::a::device_selection::DeviceSelection::CpuOnly;
use std::fs::remove_dir_all;

#[test]
fn open_and_shutdown_without_a_task() {
    let config = core_config("core-idle", CpuOnly);
    let core = ResidentCore::open(&config).unwrap_or_else(|e| panic!("open failed: {e}"));
    assert_eq!(core.indexes.len(), 1);
    assert!(core.stats().ops.is_empty());
    assert!(core.shutdown().is_ok());
    let _ = remove_dir_all(&config.index_dir);
}
