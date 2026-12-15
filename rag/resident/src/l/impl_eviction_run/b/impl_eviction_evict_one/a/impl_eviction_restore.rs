use crate::e::abort::Abort;
use crate::d::abort_cause::AbortCause;
use crate::a::evict_key::EvictKey;
use crate::i::eviction::Eviction;
use crate::e::state_eviction::StateEviction;
use crate::l::impl_eviction_run::a::step_eviction::StepEviction;
use crate::d::tracked::Tracked;
use crate::a::lock::lock;
use crate::l::impl_eviction_run::a::step_eviction::StepEviction::Aborted;

impl Eviction {
    pub(crate) fn restore(&self, key: EvictKey, tracked: Tracked, cause: AbortCause) -> StepEviction {
        lock(&self.state).entries.entry(key).or_insert(tracked);
        Aborted(Abort { key, cause })
    }
}
