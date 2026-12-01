use crate::a::evict_key::EvictKey;
use crate::b::eviction_decision::EvictionDecision;
use crate::f::eviction_outcome::EvictionOutcome;
use std::iter::Iterator;
use std::vec::Vec;

pub(crate) fn victims(out: &EvictionOutcome) -> Vec<u64> {
    out.decisions.iter().map(|d| d.victim.0).collect()
}
