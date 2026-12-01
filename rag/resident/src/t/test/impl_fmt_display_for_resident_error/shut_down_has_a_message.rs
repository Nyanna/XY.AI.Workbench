use crate::t::resident_error::ResidentError;

#[test]
fn shut_down_has_a_message() {
    assert!(ResidentError::ShutDown.to_string().contains("shut down"));
}
