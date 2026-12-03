use crate::a::entry_id::EntryId;
use crate::b::region_handle::RegionHandle;
use crate::e::gpu_write_ticket::GpuWriteTicket;
use crate::o::kernel_slot::KernelSlot;
use crate::t::chunk_meta::ChunkMeta;
use std::vec::Vec;

/// An IndexWrite whose kernel writes are in flight. `slots`, `metas` and `entries` follow the
/// write plan's order.
pub(crate) struct PendingIndexWrite {
    pub(crate) entries: Vec<EntryId>,
    pub(crate) metas: Vec<ChunkMeta>,
    pub(crate) slots: Vec<KernelSlot>,
    /// Workspace region of the input rows, released once the writes completed.
    pub(crate) input: RegionHandle,
    /// One ticket per kernel launch, in launch order; they keep the input views alive.
    pub(crate) tickets: Vec<GpuWriteTicket>,
}
