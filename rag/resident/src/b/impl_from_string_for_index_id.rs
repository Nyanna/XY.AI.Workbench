use crate::a::index_id::IndexId;
use std::convert::From;
use std::string::String;

impl From<String> for IndexId {
    fn from(s: String) -> Self {
        Self(s)
    }
}
