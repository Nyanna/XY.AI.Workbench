use crate::e::abort::Abort;
use crate::a::evict_key::EvictKey;
use crate::a::evict_reason::EvictReason;
use crate::i::eviction::Eviction;
use crate::b::eviction_decision::EvictionDecision;
use crate::f::eviction_outcome::EvictionOutcome;
use crate::l::impl_eviction_run::a::step_eviction::StepEviction;
use crate::a::tier_eviction::TierEviction;
use std::default::Default;
use std::option::Option::Some;
use std::vec::Vec;
use crate::l::impl_eviction_run::a::step_eviction::StepEviction::Aborted;
use crate::l::impl_eviction_run::a::step_eviction::StepEviction::Evicted;
use crate::l::impl_eviction_run::a::step_eviction::StepEviction::Gone;
use crate::l::impl_eviction_run::a::step_eviction::StepEviction::Skipped;

impl Eviction {
    pub(crate) fn run(
        &self,
        tier: TierEviction,
        keys: Vec<EvictKey>,
        reason: EvictReason,
    ) -> EvictionOutcome {
        let mut out = EvictionOutcome::default();
        for key in keys {
            match self.evict_one(key, tier, reason) {
                Evicted(decision) => out.decisions.push(decision),
                Skipped => out.skipped.push(key),
                Gone => {}
                Aborted(abort) => {
                    out.aborted = Some(abort);
                    break;
                }
            }
        }
        out
    }
}
