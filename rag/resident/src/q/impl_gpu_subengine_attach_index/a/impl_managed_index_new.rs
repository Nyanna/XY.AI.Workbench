use crate::f::index_manager::IndexManager;
use crate::g::managed_index::ManagedIndex;
use std::sync::Arc;

impl ManagedIndex {
    pub(crate) fn new(manager: Arc<IndexManager>) -> ManagedIndex {
        ManagedIndex { manager }
    }
}
