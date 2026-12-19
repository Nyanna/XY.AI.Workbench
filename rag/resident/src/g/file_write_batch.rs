use std::fmt::{Debug, Formatter};
use std::sync::Arc;
use crate::a::entry_id::EntryId;
use crate::g::index_store::IndexStore;
use std::fmt::Result as FmtResult;
use crate::c::file_task::FileTaskGuard;
pub(crate) struct FileWriteBatch {
    pub(crate) store: Arc<IndexStore>,
    pub(crate) entries: Vec<(EntryId, Vec<u8>)>,
    pub(crate) persist: bool,
    pub(crate) embedded: usize,
    pub(crate) _guard: Option<FileTaskGuard>,
}
impl Debug for FileWriteBatch {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        f.debug_struct("FileWriteBatch").field("rows", &self.entries.len()).finish()
    }
}
