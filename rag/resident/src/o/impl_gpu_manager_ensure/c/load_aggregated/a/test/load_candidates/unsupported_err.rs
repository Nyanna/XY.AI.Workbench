use crate::c::resolve_error::ResolveError;
use std::string::ToString;

pub(crate) fn unsupported_err(method: &str) -> ResolveError {
    ResolveError::Unsupported {
        method: method.to_string(),
    }
}
