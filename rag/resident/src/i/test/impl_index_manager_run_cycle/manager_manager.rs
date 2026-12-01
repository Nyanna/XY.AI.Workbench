use crate::a::index_id::IndexId;
use crate::f::index_manager::IndexManager;
use crate::c::impl_cycle_observer_for_no_cycle_observer::a::no_cycle_observer::NoCycleObserver;
use std::sync::Arc;

pub(crate) fn managerManager() -> IndexManager {
    IndexManager::with_observer(IndexId::new("idx"), Arc::new(NoCycleObserver))
}
