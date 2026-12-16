use std::sync::Arc;
use std::vec::Vec;

pub(crate) enum Backing {
    Mapped(Arc<memmap2::Mmap>),
    Heap(Vec<u8>),
}
