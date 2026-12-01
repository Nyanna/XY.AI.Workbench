use crate::c::advice_slot::AdviceSlot;
use crate::f::file_lazy_index::FileLazyIndex;
use crate::b::index_header::IndexHeader;
use crate::e::index_slot::IndexSlot;
use crate::a::open_options::OpenOptions;
use std::default::Default;
use std::path::PathBuf;
use std::sync::Arc;

impl FileLazyIndex {
    pub(crate) fn new(path: PathBuf, header: IndexHeader, open: OpenOptions, slot: IndexSlot) -> Self {
        Self {
            path,
            header,
            open,
            slot,
            advice: Arc::new(AdviceSlot::default()),
        }
    }
}

#[cfg(test)]
#[path = "test/impl_file_lazy_index_new.rs"]
mod tests;
