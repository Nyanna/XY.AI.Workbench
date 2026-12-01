use crate::k::kernel_sync::KernelSync;
use crate::i::lane_state::LaneState;
use crate::j::registry::Registry;
use std::clone::Clone;
use std::ops::Deref;
use std::option::Option::Some;
use std::sync::Arc;

impl KernelSync {
    pub(crate) fn lane_state_or_insert(&self, key: usize) -> Arc<LaneState> {
        if let Some(state) = self.lane_state(key) {
            return state;
        }
        let _guard = self.register_guard.lock();
        if let Some(state) = self.lane_state(key) {
            return state;
        }
        let state = Arc::new(LaneState::new());
        let mut next: Registry = (**self.lanes.load()).clone();
        next.insert(key, state.clone());
        self.lanes.store(Arc::new(next));
        state
    }
}
