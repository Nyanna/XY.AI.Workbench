use crate::d::built_encoder::BuiltEncoder;
use crate::a::encoder_build_error::EncoderBuildError;
use std::marker::Send;
use std::marker::Sync;

#[test]
fn types_are_send_syncEncoderBuild() {
    fn assert_send_sync<T: Send + Sync + 'static>() {}
    assert_send_sync::<BuiltEncoder>();
    assert_send_sync::<EncoderBuildError>();
}
