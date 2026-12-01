use crate::b::entry_ref::EntryRef;
use crate::a::generation::Generation;
use crate::b::hit_resolve_error::HitResolveError;
use crate::i::manifest::Manifest;
use crate::f::segment_binding::SegmentBinding;
use crate::g::segment_directory::SegmentDirectory;
use crate::a::slot_kernel::SlotKernel;
use crate::k::resolve_with_binding::resolve_with_binding;
use std::result::Result;

/// Segment generation and slot to the entry reference within `manifest`.
pub(crate) fn resolve_location(
    manifest: &Manifest,
    dir: &dyn SegmentDirectory,
    generation: Generation,
    slot: SlotKernel,
) -> Result<EntryRef, HitResolveError> {
    resolve_with_binding(manifest, dir, generation, slot).map(|(entry, _)| entry)
}
