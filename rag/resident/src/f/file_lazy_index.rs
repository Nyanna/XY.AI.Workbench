use crate::c::advice_slot::AdviceSlot;
use crate::b::index_header::IndexHeader;
use crate::e::index_slot::IndexSlot;
use crate::a::open_options_open::OpenOptionsOpen;
use std::path::PathBuf;
use std::sync::Arc;

/// Opens the index file on the first successful `get` and then always returns the same instance.
pub(crate) struct FileLazyIndex {
    pub(crate) path: PathBuf,
    pub(crate) header: IndexHeader,
    pub(crate) open: OpenOptionsOpen,
    pub(crate) slot: IndexSlot,
    pub(crate) advice: Arc<AdviceSlot>,
}
