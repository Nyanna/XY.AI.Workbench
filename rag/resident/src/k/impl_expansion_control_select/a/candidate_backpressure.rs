use crate::a::resource_kind::ResourceKind;
use std::clone::Clone;
use std::option::Option;

/// A task waiting for expansion, with the advance report for its first operation.
#[derive(Debug, Clone)]
pub(crate) struct CandidateBackpressure<T> {
    pub(crate) item: T,
    /// `None` means unknown or not reported.
    pub(crate) first_kind: Option<ResourceKind>,
}
