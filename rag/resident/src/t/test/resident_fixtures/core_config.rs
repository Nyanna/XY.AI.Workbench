use crate::t::device_selection::DeviceSelection;
use crate::t::resident_config::ResidentConfig;
use crate::t::resident_fixtures::scratch_dir::scratch_dir;
use std::path::Path;

/// Configuration over the repository model with the index `docs` in a fresh scratch directory.
pub(crate) fn core_config(tag: &str, devices: DeviceSelection) -> ResidentConfig {
    let model_dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("model/multilingual-e5-small");
    let mut config = ResidentConfig::new(model_dir, scratch_dir(tag));
    config.devices = devices;
    config.indexes = vec!["docs".to_string()];
    config
}
