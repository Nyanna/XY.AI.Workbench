#[cfg(test)]
use crate::b::content_hash_reader::content_hash_reader::tests::failing_change::FailingChange;
use crate::b::content_hash_reader::content_hash_reader::content_hash_reader;
use std::io::ErrorKind;

#[test]
fn reader_propagates_other_errors() {
    let err = content_hash_reader(FailingChange).unwrap_err();
    assert_eq!(err.kind(), ErrorKind::PermissionDenied);
}
