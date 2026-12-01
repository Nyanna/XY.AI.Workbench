use crate::a::index_op_error::IndexOpError;
use std::option::Option;
use std::result::Result;

pub(crate) struct AttemptIndex<R> {
    pub(crate) result: Result<R, IndexOpError>,
    /// Bytes requested by the operation when it reported exhaustion.
    pub(crate) exhausted: Option<u64>,
}
