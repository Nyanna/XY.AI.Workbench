use crate::b::source_error_query::SourceErrorQuery;
use crate::c::top_k_error::TopKError;
use std::option::Option::None;
use std::option::Option::Some;
use std::option::Option;
use crate::c::top_k_error::TopKError::Source;
use std::error::Error;

impl Error for TopKError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Source(e) => Some(e),
            _ => None,
        }
    }
}
