use crate::a::evict_key::EvictKey;
use crate::i::eviction::Eviction;
use crate::e::state_eviction::StateEviction;
use crate::d::tracked::Tracked;
use crate::a::lock::lock;
use std::option::Option;

impl Eviction {
    pub(crate) fn priority(&self, key: EvictKey) -> Option<f64> {
        lock(&self.state).entries.get(&key).map(|t| t.priority)
    }
}
