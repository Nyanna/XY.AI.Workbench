use std::clone::Clone;
use std::marker::Copy;

/// Heap entry ordered so that the worst hit compares greatest.
#[derive(Debug, Clone, Copy)]
pub(crate) struct EntryTopk {
    pub(crate) offset: u64,
    pub(crate) score: f32,
}
