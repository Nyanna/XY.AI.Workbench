use crate::c::advice_slot::AdviceSlot;
use crate::c::format_decoder::FormatDecoder;
use crate::c::loaded_index::LoadedIndex;
use crate::a::open_error::OpenError;
use crate::a::open_options_open::OpenOptionsOpen;
use std::path::PathBuf;
use std::result::Result;
use std::sync::Arc;
use std::sync::OnceLock;

/// Lazily opened index file. IDs and stamps load on first access, vectors and payloads per batch.
pub(crate) struct LazyIndexFile {
    pub(crate) path: PathBuf,
    pub(crate) decoder: Arc<dyn FormatDecoder>,
    pub(crate) options: OpenOptionsOpen,
    pub(crate) state: OnceLock<Result<LoadedIndex, OpenError>>,
    pub(crate) advice: Arc<AdviceSlot>,
}

#[cfg(test)]
#[path = "test/lazy_index_file.rs"]
mod tests;
