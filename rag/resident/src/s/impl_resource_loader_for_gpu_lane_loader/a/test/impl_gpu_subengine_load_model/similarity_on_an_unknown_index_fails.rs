use crate::a::device_selection::DeviceSelection;
use crate::b::hit_result::HitResult;
use crate::a::precision::Precision;
use crate::b::resident_config::ResidentConfig;
use crate::p::resident_core::resident_core::ResidentCore;
use crate::a::resident_error::ResidentError;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::impl_gpu_subengine_load_model::tests::core_config::core_config;
use std::default::Default;
use std::fs;
use std::result::Result::Err;
use crate::a::device_selection::DeviceSelection::CpuOnly;
use std::fs::remove_dir_all;

#[test]
fn similarity_on_an_unknown_index_fails() {
    let config = core_config("core-unknown-index", CpuOnly);
    let core = ResidentCore::open(&config).unwrap_or_else(|e| panic!("open failed: {e}"));
    let result = core.similarity(vec![0.0; 384], "missing", 1, Precision::default());
    assert!(matches!(&result, Err(ResidentError::Index(text)) if text.contains("missing")), "{result:?}");
    assert!(matches!(core.save("missing"), Err(ResidentError::Index(_))));
    assert!(core.shutdown().is_ok());
    let _ = remove_dir_all(&config.index_dir);
}
