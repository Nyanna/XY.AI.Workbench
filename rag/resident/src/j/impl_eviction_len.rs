use crate::a::evict_key::EvictKey;
use crate::i::eviction::Eviction;
use crate::e::state_eviction::StateEviction;
use crate::d::tracked::Tracked;
use crate::a::lock::lock;

impl Eviction {
    pub(crate) fn len(&self) -> usize {
        lock(&self.state).entries.len()
    }
}
