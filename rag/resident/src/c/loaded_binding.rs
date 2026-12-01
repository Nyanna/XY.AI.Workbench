use crate::b::entry_ref::EntryRef;
use crate::a::slot_kernel::SlotKernel;
use crate::a::stamp::Stamp;
use std::clone::Clone;
use std::marker::Copy;

/// Binding delivered with a loaded segment; becomes a Bind in the update queue.
#[derive(Clone, Copy, Debug)]
pub(crate) struct LoadedBinding {
    pub(crate) entry: EntryRef,
    pub(crate) slot: SlotKernel,
    pub(crate) stamp: Stamp,
}
