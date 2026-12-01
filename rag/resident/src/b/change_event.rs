use crate::a::change_kind::ChangeKind;
use crate::a::generation::Generation;
use crate::a::manifest_generation::ManifestGeneration;
use crate::a::segment_id::SegmentId;
use std::clone::Clone;
use std::cmp::Eq;
use std::cmp::PartialEq;
use std::marker::Copy;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct ChangeEvent {
    pub(crate) kind: ChangeKind,
    pub(crate) segment_id: SegmentId,
    pub(crate) segment_generation: Generation,
    pub(crate) manifest_generation: ManifestGeneration,
}
