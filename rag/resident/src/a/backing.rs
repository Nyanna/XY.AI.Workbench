use memmap2::Mmap;
use std::sync::Arc;
use std::vec::Vec;

pub(crate) enum Backing {
    Mapped(Arc<Mmap>),
    Heap(Vec<u8>),
}
