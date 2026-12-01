use crate::f::index_manager::IndexManager;
use std::sync::Arc;

/// Gives `GpuManager` the index that the `IndexManager` has attached.
pub(crate) struct ManagedIndex {
    pub(crate) manager: Arc<IndexManager>,
}
