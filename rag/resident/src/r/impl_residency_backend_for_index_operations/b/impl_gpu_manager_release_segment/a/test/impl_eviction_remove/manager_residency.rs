use crate::a::index_id::IndexId;
use crate::f::index_manager::IndexManager;
use std::sync::Arc;

pub(crate) fn managerResidency(name: &str) -> Arc<IndexManager> {
    Arc::new(IndexManager::new(IndexId::new(name)))
}
