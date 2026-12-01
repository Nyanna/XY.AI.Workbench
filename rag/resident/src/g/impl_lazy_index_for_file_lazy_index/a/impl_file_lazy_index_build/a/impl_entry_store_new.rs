use crate::b::checksum_provider::ChecksumProvider;
use crate::a::entry_id::EntryId;
use crate::e::entry_store::EntryStore;
use crate::b::index_header::IndexHeader;
use crate::d::lazy_index_file::LazyIndexFile;
use crate::a::open_error::OpenError;
use crate::c::runtime::Runtime;
use crate::c::slot_entry::SlotEntry;
use std::collections::BTreeMap;
use std::option::Option;
use std::sync::Arc;
use std::sync::OnceLock;
use std::sync::RwLock;
use std::sync::atomic::AtomicU64;

impl EntryStore {
    pub(crate) fn new(
        header: IndexHeader,
        file: Option<Arc<LazyIndexFile>>,
        checksum: Arc<dyn ChecksumProvider>,
    ) -> Self {
        EntryStore {
            header,
            file,
            checksum,
            overlay: RwLock::new(BTreeMap::new()),
            change_seq: AtomicU64::new(0),
            saved_seq: AtomicU64::new(0),
            runtime: OnceLock::new(),
        }
    }
}
