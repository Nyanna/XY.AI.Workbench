use crate::a::generation::Generation;
use crate::m::impl_communication_slot_complete::d::impl_communication_slot_run_pass::b::resolve_hits::a::hit_location::HitLocation;
use crate::a::slot_kernel::SlotKernel;

pub(crate) fn loc(generation: u64, slot: u32, score: f32) -> HitLocation {
    HitLocation {
        generation: Generation(generation),
        slot: SlotKernel(slot),
        score,
    }
}
