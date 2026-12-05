use crate::t::chunking_config::ChunkingConfig;
use crate::t::device_selection::DeviceSelection;
use crate::t::resident_config::ResidentConfig;
use crate::t::tree_filter::TreeFilter;
use std::convert::Into;
use std::path::PathBuf;
impl ResidentConfig {
    pub fn new(model_dir: impl Into<PathBuf>, index_dir: impl Into<PathBuf>) -> Self {
        Self {
            model_dir: model_dir.into(),
            index_dir: index_dir.into(),
            devices: DeviceSelection::default(),
            chunking: ChunkingConfig::default(),
            filter: TreeFilter::default(),
            workers: None,
            indexes: Vec::new(),
        }
    }
}
#[cfg(test)]
#[path = "test/impl_resident_config_new.rs"]
mod tests;
