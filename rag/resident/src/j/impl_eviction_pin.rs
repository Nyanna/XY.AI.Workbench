use crate::a::evict_key::EvictKey;
use crate::i::eviction::Eviction;
use crate::a::pin_count::PinCount;
use crate::b::pin_pin::PinPin;
use crate::e::state_eviction::StateEviction;
use crate::d::tracked::Tracked;
use crate::a::lock::lock;
use std::option::Option;

impl Eviction {
    pub(crate) fn pin(&self, key: EvictKey) -> Option<PinPin<EvictKey>> {
        let st = lock(&self.state);
        st.entries.get(&key).map(|t| PinPin::new(key, &t.pins))
    }
}
