use crate::a::chunking_config::ChunkingConfig;
use crate::a::device_selection::DeviceSelection;
use crate::a::tree_filter::TreeFilter;
use std::clone::Clone;
use std::cmp::Eq;
use std::cmp::PartialEq;
use std::option::Option;
use std::path::PathBuf;
use std::string::String;
use std::vec::Vec;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResidentConfig {
    pub model_dir: PathBuf,
    pub index_dir: PathBuf,
    pub devices: DeviceSelection,
    pub chunking: ChunkingConfig,
    pub filter: TreeFilter,
    /// `None` lets the engine choose the worker count. With a GPU, the pool has at least two workers.
    pub workers: Option<usize>,
    /// Indexes to create on open. Every `<index_dir>/<name>.parquet` is opened as well; the set
    /// of indexes is fixed while the engine runs, so a new index needs a reopen.
    pub indexes: Vec<String>,
}
