use crate::b::embedding_write::EmbeddingWrite;
use crate::a::entry_id::EntryId;
use crate::a::segment_id::SegmentId;
use crate::a::slot_kernel::SlotKernel;

pub(crate) fn writeHit(n: u64) -> EmbeddingWrite {
    EmbeddingWrite {
        entry: EntryId(n),
        segment: SegmentId(n),
        slot: SlotKernel(n as u32),
    }
}
