use crate::b::manifest_error::ManifestError;
use crate::a::segment_id::SegmentId;
use std::fmt::Display;
use std::fmt::Formatter;
use std::fmt::Result;

impl Display for ManifestError {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        match self {
            StaleGeneration { .. } => write!(f, "stale Generation"),
            DuplicateSegment(id) => {
                write!(f, "duplicate segment {}", id.0)
            }
            GenerationOverflow => {
                write!(f, "manifest generation overflow")
            }
        }
    }
}
