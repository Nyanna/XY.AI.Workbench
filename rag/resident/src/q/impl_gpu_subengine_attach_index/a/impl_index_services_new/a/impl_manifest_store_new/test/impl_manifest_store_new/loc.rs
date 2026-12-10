use crate::a::generation::Generation;
use crate::q::impl_batch_runner_for_gpu_index_write_runner::c::impl_index_sync_pass::c::impl_communication_slot_complete::b::impl_communication_slot_run_pass::b::resolve_hits::a::hit_location::HitLocation;
use crate::a::slot_kernel::SlotKernel;

pub(crate) fn loc(generation: u64, slot: u32, score: f32) -> HitLocation {
    HitLocation {
        generation: Generation(generation),
        slot: SlotKernel(slot),
        score,
    }
}
