use crate::b::entry_ref::EntryRef;
use crate::a::generation::Generation;
use crate::b::hit_resolve_error::HitResolveError;
use crate::i::manifest::Manifest;
use crate::f::segment_binding::SegmentBinding;
use crate::g::segment_directory::SegmentDirectory;
use crate::a::segment_id::SegmentId;
use crate::c::segment_spec::SegmentSpec;
use crate::e::slot_assignment::SlotAssignment;
use crate::a::slot_kernel::SlotKernel;
use std::cmp::PartialEq;
use std::iter::Iterator;
use std::option::Option::None;
use std::option::Option::Some;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use crate::b::hit_resolve_error::HitResolveError::MissingMapping;
use crate::b::hit_resolve_error::HitResolveError::StaleGeneration;

pub(crate) fn resolve_with_binding(
    manifest: &Manifest,
    dir: &dyn SegmentDirectory,
    generation: Generation,
    slot: SlotKernel,
) -> Result<(EntryRef, SegmentBinding), HitResolveError> {
    let spec = manifest
        .segments()
        .iter()
        .find(|s| s.generation() == generation)
        .ok_or(StaleGeneration)?;
    let binding = dir.binding(spec.id()).ok_or(StaleGeneration)?;
    match binding.assignment.lookup(slot) {
        Some(entry) => Ok((entry, binding)),
        None => {
            Err(MissingMapping {
                generation,
                slot,
            })
        }
    }
}
