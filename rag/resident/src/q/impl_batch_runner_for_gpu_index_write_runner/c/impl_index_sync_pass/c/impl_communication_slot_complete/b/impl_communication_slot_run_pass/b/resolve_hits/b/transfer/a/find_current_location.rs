use crate::b::entry_ref::EntryRef;
use crate::a::generation::Generation;
use crate::i::manifest::Manifest;
use crate::f::segment_binding::SegmentBinding;
use crate::g::segment_directory::SegmentDirectory;
use crate::a::segment_id::SegmentId;
use crate::c::segment_spec::SegmentSpec;
use crate::e::slot_assignment::SlotAssignment;
use crate::a::slot_kernel::SlotKernel;
use crate::a::slot_states::SlotStates;
use std::cmp::Reverse;
use std::iter::IntoIterator;
use std::iter::Iterator;
use std::option::Option;
use std::vec::Vec;

/// Newest valid location of the entry within `manifest`.
pub(crate) fn find_current_location(
    manifest: &Manifest,
    dir: &dyn SegmentDirectory,
    entry: EntryRef,
) -> Option<(Generation, SlotKernel)> {
    let specs = manifest.segments();
    let mut order: Vec<usize> = (0..specs.len()).collect();
    order.sort_by_key(|&i| Reverse((specs[i].generation().0, i)));
    order
        .into_iter()
        .find_map(|i| {
            let spec = &specs[i];
            let binding = dir.binding(spec.id())?;
            let slot = binding.assignment.slot_of_entry(entry)?;
            binding.states.is_valid(slot).then_some((spec.generation(), slot))
        })
}
