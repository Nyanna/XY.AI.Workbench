use crate::c::advice_slot::AdviceSlot;
use crate::f::file_lazy_index::FileLazyIndex;
use crate::b::index_header::IndexHeader;
use crate::e::index_slot::IndexSlot;
use crate::a::open_options_open::OpenOptionsOpen;
use std::default::Default;
use std::path::PathBuf;
use std::sync::Arc;

impl FileLazyIndex {
    pub(crate) fn new(path: PathBuf, header: IndexHeader, open: OpenOptionsOpen, slot: IndexSlot) -> Self {
        Self {
            path,
            header,
            open,
            slot,
            advice: Arc::new(AdviceSlot::default()),
        }
    }
}
