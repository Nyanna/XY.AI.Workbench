use crate::a::index_id::IndexId;
use std::borrow::ToOwned;
use std::convert::From;

impl From<&str> for IndexId {
    fn from(s: &str) -> Self {
        Self(s.to_owned())
    }
}
