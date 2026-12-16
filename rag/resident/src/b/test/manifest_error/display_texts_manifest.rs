use crate::b::manifest_error::ManifestError;
use crate::a::segment_id::SegmentId;
use crate::a::sync_error_manifest::SyncErrorManifest;
use crate::b::manifest_error::ManifestError::StaleGeneration;
use std::convert::Into;
use std::string::ToString;

#[test]
fn display_textsManifest() {
    let e = StaleGeneration {
        current: 3,
        got: 2,
    };
    assert_eq!(e.to_string(), "stale Generation");
    assert!(ManifestError::DuplicateSegment(SegmentId(9)).to_string().contains('9'));
    assert!(SyncErrorManifest { cause : "boom".into() } .to_string().contains("boom"));
}
