use crate::a::evict_key::EvictKey;
use crate::i::eviction::Eviction;
use crate::a::pin_count::PinCount;
use crate::e::state_eviction::StateEviction;
use crate::d::tracked::Tracked;
use crate::a::lock::lock;

impl Eviction {
    pub(crate) fn is_pinned(&self, key: EvictKey) -> bool {
        lock(&self.state).entries.get(&key).is_some_and(|t| !t.pins.is_unpinned())
    }
}
