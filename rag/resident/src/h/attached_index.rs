use crate::f::file_lazy_index::FileLazyIndex;
use crate::g::index_residency::IndexResidency;
use std::sync::Arc;

pub(crate) struct AttachedIndex {
    pub(crate) lazy: FileLazyIndex,
    pub(crate) residency: Arc<IndexResidency>,
    pub(crate) vector_bytes: usize,
}
