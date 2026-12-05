use crate::t::device_selection::DeviceSelection;
use crate::t::resident_error::ResidentError;
use crate::t::resident_fixtures::core_config::core_config;
use crate::t::resident_fixtures::scratch_dir::scratch_dir;
use crate::u::resident_core::ResidentCore;

#[test]
fn open_without_model_fails_with_the_model_path() {
    let mut config = core_config("core-no-model", DeviceSelection::CpuOnly);
    config.model_dir = scratch_dir("core-no-model-dir");
    match ResidentCore::open(&config) {
        Err(ResidentError::Model(text)) => {
            assert!(text.contains(&config.model_dir.display().to_string()), "{text}");
        }
        Err(other) => panic!("unexpected error: {other}"),
        Ok(_) => panic!("open must fail without a model"),
    }
    assert!(!config.index_dir.exists(), "no index may be created without a model");
}
