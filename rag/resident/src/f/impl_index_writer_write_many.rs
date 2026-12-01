use crate::a::entry_id::EntryId;
use crate::b::entry_identity::EntryIdentity;
use crate::d::index::Index;
use crate::b::index_error::IndexError;
use crate::e::index_writer::IndexWriter;
use crate::a::payload_ref::PayloadRef;
use crate::a::stamp::Stamp;
use crate::a::lock::lock;
use std::iter::IntoIterator;
use std::iter::Iterator;
use std::result::Result::Ok;
use std::result::Result;
use std::vec::Vec;

impl IndexWriter {
    pub(crate) fn write_many(
        &self,
        items: &[(EntryId, PayloadRef<'_>)],
    ) -> Result<Vec<EntryIdentity>, IndexError> {
        let _g = lock(&self.serial);
        let stamps = self.index.write_many(items)?;
        Ok(stamps.into_iter().map(|(id, stamp)| EntryIdentity::new(id, stamp)).collect())
    }
}
