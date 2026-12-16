use crate::a::device_selection::DeviceSelection;
use crate::b::resident_config::ResidentConfig;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::scratch_dir_scratch_dir::scratch_dirScratchDir;
use std::path::Path;
use std::string::ToString;

/// Configuration over the repository model with the index `docs` in a fresh scratch directory.
pub(crate) fn core_config(tag: &str, devices: DeviceSelection) -> ResidentConfig {
    let model_dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("model/multilingual-e5-small");
    let mut config = ResidentConfig::new(model_dir, scratch_dirScratchDir(tag));
    config.devices = devices;
    config.indexes = vec!["docs".to_string()];
    config
}
