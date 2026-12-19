use std::path::PathBuf;
use std::sync::Arc;

use crate::a::chunking_config::ChunkingConfig;
use crate::a::device_selection::DeviceSelection;
use crate::b::index_header::IndexHeader;
use crate::c::model_descriptor::ModelDescriptor;

#[derive(Debug, Clone)]
pub struct FileIndexConfig {
    pub model_dir: PathBuf,
    pub devices: DeviceSelection,
    pub chunking: ChunkingConfig,
    pub max_file_bytes: u64,
    pub workers: Option<usize>,
}

pub(crate) struct FileSettings {
    pub(crate) descriptor: ModelDescriptor,
    pub(crate) header: IndexHeader,
    pub(crate) normalize_query: Arc<dyn Fn(&str) -> String + Send + Sync>,
}
