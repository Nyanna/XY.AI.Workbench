use crate::a::device_selection::DeviceSelection;
use crate::b::resident_config::ResidentConfig;
use crate::p::resident_core::resident_core::ResidentCore;
use crate::a::resident_error::ResidentError;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::impl_gpu_subengine_load_model::tests::core_config::core_config;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::impl_gpu_subengine_load_model::tests::scratch_dir_scratch_dir::scratch_dirScratchDir;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::string::ToString;
use crate::a::device_selection::DeviceSelection::CpuOnly;
use crate::a::resident_error::ResidentError::Model;

#[test]
fn open_without_model_fails_with_the_model_path() {
    let mut config = core_config("core-no-model", CpuOnly);
    config.model_dir = scratch_dirScratchDir("core-no-model-dir");
    match ResidentCore::open(&config) {
        Err(Model(text)) => {
            assert!(text.contains(&config.model_dir.display().to_string()), "{text}");
        }
        Err(other) => panic!("unexpected error: {other}"),
        Ok(_) => panic!("open must fail without a model"),
    }
    assert!(!config.index_dir.exists(), "no index may be created without a model");
}
