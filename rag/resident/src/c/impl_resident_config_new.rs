use crate::a::chunking_config::ChunkingConfig;
use crate::a::device_selection::DeviceSelection;
use crate::b::resident_config::ResidentConfig;
use crate::a::tree_filter::TreeFilter;
use std::convert::Into;
use std::default::Default;
use std::option::Option::None;
use std::path::PathBuf;
use std::vec::Vec;

impl ResidentConfig {
    pub(crate) fn new(model_dir: impl Into<PathBuf>, index_dir: impl Into<PathBuf>) -> Self {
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
