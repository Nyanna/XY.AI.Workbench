use crate::b::index_header::IndexHeader;
use std::clone::Clone;

impl IndexHeader {
    pub(crate) fn with_max_stamp(&self, max_stamp: u64) -> IndexHeader {
        IndexHeader {
            max_stamp,
            ..self.clone()
        }
    }
}
