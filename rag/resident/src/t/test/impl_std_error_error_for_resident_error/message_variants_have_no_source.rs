use crate::t::resident_error::ResidentError;
use std::error::Error;

#[test]
fn message_variants_have_no_source() {
    assert!(ResidentError::Config("x".into()).source().is_none());
    assert!(ResidentError::ShutDown.source().is_none());
}
