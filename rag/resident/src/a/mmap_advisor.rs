use std::sync::Arc;
use memmap2::Mmap;

/// Concrete target over a memory mapping.
pub(crate) struct MmapAdvisor {
    pub(crate) map: Arc<Mmap>,
}
