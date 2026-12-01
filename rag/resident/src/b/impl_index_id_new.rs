use crate::a::index_id::IndexId;
use std::convert::Into;
use std::string::String;

impl IndexId {
    pub(crate) fn new(id: impl Into<String>) -> Self {
        Self(id.into())
    }
}
