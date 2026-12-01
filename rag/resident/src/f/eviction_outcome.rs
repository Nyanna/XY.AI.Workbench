use crate::e::abort::Abort;
use crate::a::evict_key::EvictKey;
use crate::b::eviction_decision::EvictionDecision;
use std::clone::Clone;
use std::cmp::PartialEq;
use std::default::Default;
use std::option::Option;
use std::vec::Vec;

#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct EvictionOutcome {
    pub(crate) decisions: Vec<EvictionDecision>,
    pub(crate) skipped: Vec<EvictKey>,
    pub(crate) aborted: Option<Abort>,
}
