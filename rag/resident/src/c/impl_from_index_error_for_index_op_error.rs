use crate::b::index_error::IndexError;
use crate::a::index_op_error::IndexOpError;
use std::convert::From;
use std::string::ToString;

impl From<IndexError> for IndexOpError {
    fn from(e: IndexError) -> Self {
        IndexOpError::Transfer(e.to_string())
    }
}
