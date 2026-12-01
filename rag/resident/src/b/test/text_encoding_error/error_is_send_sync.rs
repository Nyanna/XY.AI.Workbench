use crate::b::text_encoding_error::TextEncodingError;
use std::marker::Send;
use std::marker::Sync;

#[test]
fn error_is_send_sync() {
    fn assert_send_sync<T: Send + Sync>() {}
    assert_send_sync::<TextEncodingError>();
}
