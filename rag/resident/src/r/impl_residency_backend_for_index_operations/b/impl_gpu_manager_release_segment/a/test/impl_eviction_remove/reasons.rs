use crate::a::evict_reason::EvictReason;
use crate::b::eviction_decision::EvictionDecision;
use crate::f::eviction_outcome::EvictionOutcome;
use std::iter::Iterator;
use std::vec::Vec;

pub(crate) fn reasons(out: &EvictionOutcome) -> Vec<EvictReason> {
    out.decisions.iter().map(|d| d.reason).collect()
}
