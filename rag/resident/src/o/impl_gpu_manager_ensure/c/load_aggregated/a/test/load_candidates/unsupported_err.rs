use crate::c::resolve_error::ResolveError;
use std::string::ToString;
use crate::c::resolve_error::ResolveError::Unsupported;

pub(crate) fn unsupported_err(method: &str) -> ResolveError {
    Unsupported {
        method: method.to_string(),
    }
}
