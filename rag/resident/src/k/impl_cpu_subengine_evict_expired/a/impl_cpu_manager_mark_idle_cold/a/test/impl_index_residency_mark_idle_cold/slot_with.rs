use crate::d::index::Index;
use crate::e::index_slot::IndexSlot;
#[cfg(test)]
use crate::k::impl_cpu_subengine_evict_expired::a::impl_cpu_manager_mark_idle_cold::a::impl_index_residency_mark_idle_cold::tests::mock_index_index::MockIndexIndex;
use std::option::Option::Some;
use std::option::Option;
use std::sync::Arc;
use std::sync::OnceLock;

pub(crate) fn slot_with(index: Option<Arc<MockIndexIndex>>) -> IndexSlot {
    let slot: IndexSlot = Arc::new(OnceLock::new());
    if let Some(index) = index {
        let dynamic: Arc<dyn Index> = index;
        assert!(slot.set(dynamic).is_ok());
    }
    slot
}
