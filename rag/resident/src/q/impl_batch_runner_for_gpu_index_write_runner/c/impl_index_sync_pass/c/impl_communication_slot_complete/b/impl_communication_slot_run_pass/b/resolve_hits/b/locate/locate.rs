use crate::a::addr::Addr;
use crate::d::addr_layout::AddrLayout;
use crate::a::addr_layout_error::AddrLayoutError;
use crate::a::fixed_layout::FixedLayout;
use crate::a::generation::Generation;
use crate::q::impl_batch_runner_for_gpu_index_write_runner::c::impl_index_sync_pass::c::impl_communication_slot_complete::b::impl_communication_slot_run_pass::b::resolve_hits::a::hit_location::HitLocation;
use crate::b::hit_resolve_error::HitResolveError;
use crate::b::kernel_hit::KernelHit;
use crate::i::manifest::Manifest;
use crate::f::segment_binding::SegmentBinding;
use crate::g::segment_directory::SegmentDirectory;
use crate::a::segment_id::SegmentId;
use crate::c::segment_spec::SegmentSpec;
use crate::e::slot_assignment::SlotAssignment;
use crate::a::slot_kernel::SlotKernel;
use std::cmp::Ord;
use std::option::Option::None;
use std::option::Option::Some;
use std::option::Option;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use crate::b::hit_resolve_error::HitResolveError::SlotOutOfRange;
use crate::d::addr_layout::AddrLayout::Fixed;

/// Converts a kernel hit into segment generation, slot and score, relative to
/// the manifest whose table the kernel read.
pub(crate) fn locate(
    manifest: &Manifest,
    dir: &dyn SegmentDirectory,
    hit: KernelHit,
) -> Result<HitLocation, HitResolveError> {
    let addr = hit.addr.0;
    for spec in manifest.segments() {
        let slot = if spec.slot_stride() > 0 {
            fixed_slot(spec, addr)
        } else {
            match dir.binding(spec.id()) {
                Some(binding) => variable_slot(spec, &binding.assignment, addr),
                None => None,
            }
        };
        if let Some(slot) = slot {
            return Ok(HitLocation {
                generation: spec.generation(),
                slot,
                score: hit.score,
            });
        }
    }
    Err(SlotOutOfRange)
}

pub(crate) fn fixed_slot(spec: &SegmentSpec, addr: u64) -> Option<SlotKernel> {
    let layout = FixedLayout::new(spec.start().0, spec.slot_stride(), spec.slot_count())
        .ok()?;
    Fixed(layout).slot_of(Addr(addr))
}

pub(crate) fn variable_slot(
    spec: &SegmentSpec,
    assignment: &SlotAssignment,
    addr: u64,
) -> Option<SlotKernel> {
    let slot = assignment.slot_of(Addr(addr))?;
    (slot.0 < spec.slot_count().min(assignment.slot_count())).then_some(slot)
}
