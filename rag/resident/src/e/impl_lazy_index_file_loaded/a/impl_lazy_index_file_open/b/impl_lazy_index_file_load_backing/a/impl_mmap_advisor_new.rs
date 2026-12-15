use crate::a::mmap_advisor::MmapAdvisor;
use std::sync::Arc;
use memmap2::Mmap;

impl MmapAdvisor {
    pub(crate) fn new(map: Arc<Mmap>) -> Self {
        Self { map }
    }
}

#[cfg(test)]
#[path = "test/impl_mmap_advisor_new.rs"]
mod tests;
