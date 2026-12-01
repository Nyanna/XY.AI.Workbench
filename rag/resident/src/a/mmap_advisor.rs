use std::sync::Arc;

/// Concrete target over a memory mapping.
pub(crate) struct MmapAdvisor {
    pub(crate) map: Arc<memmap2::Mmap>,
}
