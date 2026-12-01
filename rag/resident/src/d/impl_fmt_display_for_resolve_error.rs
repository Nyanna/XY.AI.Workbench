use crate::b::index_error::IndexError;
use crate::c::resolve_error::ResolveError;
use crate::a::scope_kind::ScopeKind;
use std::fmt;

impl fmt::Display for ResolveError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ResolveError::Unsupported { method } => {
                write!(f, "scope not supported: {method}")
            }
            ResolveError::IndexUnavailable => f.write_str("index not available"),
            ResolveError::DuplicateResolver { kind } => {
                write!(f, "resolver already registered for scope kind {}", kind.name())
            }
            ResolveError::Index(e) => write!(f, "index error: {e}"),
        }
    }
}
