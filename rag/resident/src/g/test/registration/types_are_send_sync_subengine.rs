use crate::g::registration::Registration;
use crate::b::subengine_error::SubengineError;
use std::marker::Send;
use std::marker::Sync;

#[test]
fn types_are_send_syncSubengine() {
    fn assert_static<T: Send + Sync + 'static>() {}
    fn assert_send_sync<T: Send + Sync>() {}
    assert_static::<SubengineError>();
    assert_send_sync::<Registration>();
}
