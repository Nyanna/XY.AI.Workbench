use crate::a::evict_key::EvictKey;
use crate::i::eviction::Eviction;
use crate::e::state_eviction::StateEviction;
use crate::c::track_spec::TrackSpec;
use crate::d::tracked::Tracked;
use crate::a::lock::lock;
use std::option::Option;

impl Eviction {
    /// Stops tracking only; no table change and no release.
    pub(crate) fn remove(&self, key: EvictKey) -> Option<u64> {
        lock(&self.state).entries.remove(&key).map(|t| t.spec.size)
    }
}

#[cfg(test)]
#[path = "test/impl_eviction_remove.rs"]
mod tests;
