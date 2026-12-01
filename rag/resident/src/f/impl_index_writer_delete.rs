use crate::a::entry_id::EntryId;
use crate::d::index::Index;
use crate::b::index_error::IndexError;
use crate::e::index_writer::IndexWriter;
use crate::a::stamp::Stamp;
use crate::a::lock::lock;
use std::option::Option;
use std::result::Result;

impl IndexWriter {
    pub(crate) fn delete(&self, id: EntryId) -> Result<Option<Stamp>, IndexError> {
        let _g = lock(&self.serial);
        self.index.delete(id)
    }
}
