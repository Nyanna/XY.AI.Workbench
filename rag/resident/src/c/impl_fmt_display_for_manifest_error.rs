use crate::b::manifest_error::ManifestError;
use crate::a::segment_id::SegmentId;
use std::fmt;

impl fmt::Display for ManifestError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ManifestError::StaleGeneration { .. } => write!(f, "stale Generation"),
            ManifestError::DuplicateSegment(id) => {
                write!(f, "duplicate segment {}", id.0)
            }
            ManifestError::GenerationOverflow => {
                write!(f, "manifest generation overflow")
            }
        }
    }
}
