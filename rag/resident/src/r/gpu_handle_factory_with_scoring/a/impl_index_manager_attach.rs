use crate::d::index::Index;
use crate::a::index_id::IndexId;
use crate::f::index_manager::IndexManager;
use crate::e::state_manager::StateManager;
use std::mem::drop;
use std::option::Option::Some;
use std::sync::Arc;
use tracing::warn;

impl IndexManager {
    pub(crate) fn attach(&self, index: Arc<dyn Index>) -> bool {
        let mut state = self.lock();
        if state.index.is_some() {
            drop(state);
            tracing::warn!(
                index_id = % self.index_id, "index already attached; attach ignored"
            );
            return false;
        }
        state.index = Some(index);
        true
    }
}
