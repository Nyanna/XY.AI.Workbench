use crate::a::chunking_config::ChunkingConfig;
use crate::a::device_selection::DeviceSelection;
use crate::b::resident_config::ResidentConfig;
use crate::a::tree_filter::TreeFilter;
use std::default::Default;
use std::option::Option::None;
use std::path::Path;

#[test]
fn new_keeps_paths_and_applies_defaults() {
    let config = ResidentConfig::new("model/e5", Path::new("/var/index"));
    assert_eq!(config.model_dir, Path::new("model/e5"));
    assert_eq!(config.index_dir, Path::new("/var/index"));
    assert_eq!(config.devices, DeviceSelection::Dual);
    assert_eq!(config.chunking, ChunkingConfig::default());
    assert_eq!(config.filter, TreeFilter::default());
    assert_eq!(config.workers, None);
    assert!(config.indexes.is_empty());
}
