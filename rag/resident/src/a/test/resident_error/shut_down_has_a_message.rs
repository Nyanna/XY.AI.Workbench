use crate::a::resident_error::ResidentError;
use std::string::ToString;

#[test]
fn shut_down_has_a_message() {
    assert!(ResidentError::ShutDown.to_string().contains("shut down"));
}
