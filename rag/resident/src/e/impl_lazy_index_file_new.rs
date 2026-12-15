use crate::c::advice_slot::AdviceSlot;
use crate::c::format_decoder::FormatDecoder;
use crate::d::lazy_index_file::LazyIndexFile;
use crate::c::loaded_index::LoadedIndex;
use crate::a::open_error::OpenError;
use crate::a::open_options_open::OpenOptionsOpen;
use std::convert::Into;
use std::default::Default;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::OnceLock;

impl LazyIndexFile {
    pub(crate) fn new(
        path: impl Into<PathBuf>,
        decoder: Arc<dyn FormatDecoder>,
        options: OpenOptionsOpen,
    ) -> Self {
        LazyIndexFile {
            path: path.into(),
            decoder,
            options,
            state: OnceLock::new(),
            advice: Arc::new(AdviceSlot::default()),
        }
    }
}
