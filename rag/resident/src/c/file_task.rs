use std::ops::Range;
use std::path::PathBuf;
use crate::a::chunking_config::ChunkingConfig;
use crate::b::index_header::IndexHeader;
use crate::a::extensions::Extensions;
use std::sync::Arc;
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FileIndexDelta {
    pub remove: Vec<Range<usize>>,
    pub add: Vec<Range<usize>>,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct FileTask {
    pub(crate) root: PathBuf,
    pub(crate) relative: PathBuf,
    pub(crate) destination: PathBuf,
    pub(crate) max_bytes: u64,
    pub(crate) header: IndexHeader,
    pub(crate) chunking: ChunkingConfig,
    pub(crate) delta: Option<FileIndexDelta>,
    pub(crate) persist: bool,
    pub(crate) extensions: Extensions,
}
pub(crate) type FileTaskGuard = Arc<dyn Send + Sync>;
