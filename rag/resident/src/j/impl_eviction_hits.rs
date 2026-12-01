use crate::a::evict_key::EvictKey;
use crate::i::eviction::Eviction;
use crate::e::state_eviction::StateEviction;
use crate::d::tracked::Tracked;
use crate::a::lock::lock;
use std::option::Option;

impl Eviction {
    pub(crate) fn hits(&self, key: EvictKey) -> Option<u64> {
        lock(&self.state).entries.get(&key).map(|t| t.hits)
    }
}
