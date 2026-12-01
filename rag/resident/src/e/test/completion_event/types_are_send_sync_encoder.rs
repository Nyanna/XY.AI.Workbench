use crate::e::completion_event::CompletionEvent;
use crate::c::encoder::Encoder;
use crate::a::encoder_error::EncoderError;
use std::marker::Send;
use std::marker::Sync;

#[test]
fn types_are_send_syncEncoder() {
    fn assert_send_sync<T: Send + Sync + 'static>() {}
    assert_send_sync::<Encoder>();
    assert_send_sync::<CompletionEvent>();
    assert_send_sync::<EncoderError>();
}
