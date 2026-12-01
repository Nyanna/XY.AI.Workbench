use crate::a::manifest_generation::ManifestGeneration;
use crate::a::segment_id::SegmentId;
use std::clone::Clone;
use std::cmp::Eq;
use std::cmp::PartialEq;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum ManifestError {
    StaleGeneration { current: ManifestGeneration, got: ManifestGeneration },
    DuplicateSegment(SegmentId),
    GenerationOverflow,
}

#[cfg(test)]
#[path = "test/manifest_error.rs"]
mod tests;
