use crate::b::source_error_query::SourceErrorQuery;
use crate::c::top_k_error::TopKError;
use std::option::Option::None;
use std::option::Option::Some;
use std::option::Option;

impl std::error::Error for TopKError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            TopKError::Source(e) => Some(e),
            _ => None,
        }
    }
}
