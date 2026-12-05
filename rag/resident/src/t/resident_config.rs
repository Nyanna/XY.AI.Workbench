use crate::t::chunking_config::ChunkingConfig;
use crate::t::device_selection::DeviceSelection;
use crate::t::tree_filter::TreeFilter;
use std::path::PathBuf;
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResidentConfig {
    pub model_dir: PathBuf,
    pub index_dir: PathBuf,
    pub devices: DeviceSelection,
    pub chunking: ChunkingConfig,
    pub filter: TreeFilter,
    /// `None` lets the engine choose the worker count.
    pub workers: Option<usize>,
    /// Indexes to create on open. Every `<index_dir>/<name>.parquet` is opened as well; the set
    /// of indexes is fixed while the engine runs, so a new index needs a reopen.
    pub indexes: Vec<String>,
}
