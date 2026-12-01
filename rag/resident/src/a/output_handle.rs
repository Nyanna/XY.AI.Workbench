use std::sync::Arc;
use std::sync::OnceLock;

/// Cloneable read-only view on the output cell of one node. Clones refer to the same cell.
pub(crate) struct OutputHandle<T> {
    pub(crate) cell: Arc<OnceLock<T>>,
}
