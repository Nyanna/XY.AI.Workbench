use crate::b::index_error::IndexError;
use crate::a::scope_kind::ScopeKind;
use std::clone::Clone;
use std::cmp::PartialEq;
use std::string::String;

#[derive(Debug, Clone, PartialEq)]
pub(crate) enum ResolveError {
    Unsupported { method: String },
    IndexUnavailable,
    DuplicateResolver { kind: ScopeKind },
    Index(IndexError),
}
