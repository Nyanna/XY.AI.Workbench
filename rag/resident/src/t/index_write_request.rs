use crate::a::entry_id::EntryId;
use crate::a::index_id::IndexId;
use std::clone::Clone;
use std::cmp::PartialEq;
use std::vec::Vec;

/// Index entries of an embedding task: one `(id, meta)` per input text, in input order.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct IndexWriteRequest {
    pub(crate) index: IndexId,
    pub(crate) entries: Vec<(EntryId, Vec<u8>)>,
}
