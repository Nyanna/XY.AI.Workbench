use crate::b::entry_error::EntryError;
use crate::a::entry_id::EntryId;
use crate::e::entry_store::EntryStore;
use crate::a::meta_source::MetaSource;
use crate::a::stamp::Stamp;
use std::result::Result;
use crate::a::meta_source::MetaSource::Given;

impl EntryStore {
    pub(crate) fn upsert(
        &self,
        id: EntryId,
        vector: &[u8],
        meta: &[u8],
    ) -> Result<Stamp, EntryError> {
        self.upsert_with(id, vector, Given(meta))
    }
}
