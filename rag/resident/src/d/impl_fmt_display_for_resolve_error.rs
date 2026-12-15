use crate::b::index_error::IndexError;
use crate::c::resolve_error::ResolveError;
use crate::a::scope_kind::ScopeKind;
use std::fmt;
use crate::c::resolve_error::ResolveError::DuplicateResolver;
use crate::c::resolve_error::ResolveError::Index;
use crate::c::resolve_error::ResolveError::IndexUnavailable;
use crate::c::resolve_error::ResolveError::Unsupported;
use std::fmt::Display;
use std::fmt::Formatter;
use std::fmt::Result;

impl Display for ResolveError {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        match self {
            Unsupported { method } => {
                write!(f, "scope not supported: {method}")
            }
            IndexUnavailable => f.write_str("index not available"),
            DuplicateResolver { kind } => {
                write!(f, "resolver already registered for scope kind {}", kind.name())
            }
            Index(e) => write!(f, "index error: {e}"),
        }
    }
}
