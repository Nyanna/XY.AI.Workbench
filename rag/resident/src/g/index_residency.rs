use crate::f::inner_index::InnerIndex;
use std::sync::Arc;

/// Keeps file-backed index data resident and reads entries through the blocking pool.
pub(crate) struct IndexResidency {
    pub(crate) inner: Arc<InnerIndex>,
}

#[cfg(test)]
#[path = "test/index_residency.rs"]
mod tests;
