use crate::a::residency_error_index::ResidencyErrorIndex;
use std::string::ToString;

#[test]
fn residency_error_displays_its_text() {
    assert_eq!(ResidencyErrorIndex::NotAttached.to_string(), "index not attached");
    assert_eq!(ResidencyErrorIndex::TaskAborted.to_string(), "read task aborted");
}
