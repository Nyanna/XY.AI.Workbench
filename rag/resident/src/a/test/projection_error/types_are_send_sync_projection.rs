use crate::a::projection::Projection;
use crate::a::projection_error::ProjectionError;
use std::marker::Send;
use std::marker::Sync;

#[test]
fn types_are_send_syncProjection() {
    fn assert_send_sync<T: Send + Sync + 'static>() {}
    assert_send_sync::<Projection>();
    assert_send_sync::<ProjectionError>();
}
