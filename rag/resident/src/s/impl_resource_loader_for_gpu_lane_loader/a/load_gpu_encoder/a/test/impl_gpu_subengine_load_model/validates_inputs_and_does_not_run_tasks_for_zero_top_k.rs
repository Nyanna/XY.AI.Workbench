use crate::r::impl_resident_stats::b::device_stats::DeviceStats;
use crate::b::hit_result::HitResult;
use crate::a::precision::Precision;
use crate::b::resident_config::ResidentConfig;
use crate::p::resident_core::resident_core::ResidentCore;
use crate::a::resident_error::ResidentError;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::core_config::core_config;
use crate::a::device_selection::DeviceSelection::CpuOnly;
use std::default::Default;
use std::fs::remove_dir_all;
use std::result::Result::Err;
#[test]
fn validates_inputs_and_does_not_run_tasks_for_zero_top_k() {
    let config = core_config("search-validation", CpuOnly);
    let core = ResidentCore::open(&config).unwrap();
    let before = core.stats();
    let precision = Precision::MOST_PRECISE;
    assert!(
        matches!(core.search_vector(" \n", "docs", 1, precision),
        Err(ResidentError::Config(_)))
    );
    assert!(
        matches!(core.search_vector("Rust", "missing", 0, precision),
        Err(ResidentError::Config(_)))
    );
    assert!(core.search_vector("Rust", "docs", 0, precision).unwrap().is_empty());
    assert_eq!(core.stats(), before);
    core.shutdown().unwrap();
    let _ = remove_dir_all(&config.index_dir);
}
