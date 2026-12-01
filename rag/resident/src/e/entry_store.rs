use crate::b::checksum_provider::ChecksumProvider;
use crate::a::entry_id::EntryId;
use crate::b::index_header::IndexHeader;
use crate::d::lazy_index_file::LazyIndexFile;
use crate::a::open_error::OpenError;
use crate::c::runtime::Runtime;
use crate::c::slot_entry::SlotEntry;
use std::collections::BTreeMap;
use std::option::Option;
use std::result::Result;
use std::sync::Arc;
use std::sync::OnceLock;
use std::sync::RwLock;
use std::sync::atomic::AtomicU64;

pub(crate) struct EntryStore {
    pub(crate) header: IndexHeader,
    pub(crate) file: Option<Arc<LazyIndexFile>>,
    pub(crate) checksum: Arc<dyn ChecksumProvider>,
    pub(crate) overlay: RwLock<BTreeMap<EntryId, SlotEntry>>,
    pub(crate) change_seq: AtomicU64,
    pub(crate) saved_seq: AtomicU64,
    pub(crate) runtime: OnceLock<Result<Runtime, OpenError>>,
}

#[cfg(test)]
#[path = "test/entry_store.rs"]
mod tests;
