use crate::d::abort_cause::AbortCause;
use crate::a::evict_key::EvictKey;
use std::clone::Clone;
use std::cmp::Eq;
use std::cmp::PartialEq;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Abort {
    pub(crate) key: EvictKey,
    pub(crate) cause: AbortCause,
}
