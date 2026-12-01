use crate::e::abort::Abort;
use crate::b::eviction_decision::EvictionDecision;

pub(crate) enum StepEviction {
    Evicted(EvictionDecision),
    Skipped,
    Gone,
    Aborted(Abort),
}
