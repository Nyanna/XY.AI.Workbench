use crate::b::source_error_query::SourceErrorQuery;
use crate::c::top_k_error::TopKError;
use crate::c::top_k_error::TopKError::Source;
use std::error::Error;
use std::option::Option::None;
use std::option::Option::Some;
use std::option::Option;

impl Error for TopKError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Source(e) => Some(e),
            _ => None,
        }
    }
}
