use crate::a::entry_id::EntryId;
use crate::b::entry_identity::EntryIdentity;
use crate::d::index::Index;
use crate::b::index_error::IndexError;
use crate::e::index_writer::IndexWriter;
use crate::a::payload_ref::PayloadRef;
use crate::a::stamp::Stamp;
use crate::a::lock::lock;
use std::result::Result::Ok;
use std::result::Result;

impl IndexWriter {
    pub(crate) fn write(
        &self,
        id: EntryId,
        payload: PayloadRef<'_>,
    ) -> Result<EntryIdentity, IndexError> {
        let _g = lock(&self.serial);
        let stamp = self.index.write(id, payload)?;
        Ok(EntryIdentity::new(id, stamp))
    }
}

#[cfg(test)]
#[path = "test/impl_index_writer_write.rs"]
mod tests;
