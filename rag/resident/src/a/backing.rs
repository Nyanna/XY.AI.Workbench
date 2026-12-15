use std::sync::Arc;
use std::vec::Vec;
use memmap2::Mmap;

pub(crate) enum Backing {
    Mapped(Arc<Mmap>),
    Heap(Vec<u8>),
}
