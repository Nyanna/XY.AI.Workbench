use crate::c::top_k_error::TopKError::Source;
use crate::b::source_error_query::SourceErrorQuery;
use crate::c::top_k_error::TopKError;
use std::convert::From;

impl From<SourceErrorQuery> for TopKError {
    fn from(e: SourceErrorQuery) -> Self {
        Source(e)
    }
}
