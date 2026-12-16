use crate::b::index_error::IndexError::Backend;
use crate::b::index_error::IndexError;
use crate::d::reference_index::ReferenceIndex;
use crate::a::stamp::Stamp;
use crate::a::stamp_counter::StampCounter;
use crate::a::stamp_error::StampError;
use std::result::Result;
use std::string::ToString;

impl ReferenceIndex {
    pub(crate) fn next_stamp(&self) -> Result<Stamp, IndexError> {
        self.counter.next().map_err(|e| Backend(e.to_string()))
    }
}
