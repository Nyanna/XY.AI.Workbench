use crate::b::hit_result::HitResult;
use crate::a::result_kind::ResultKind;
use crate::c::task_result::TaskResult;
use std::marker::Send;
use std::marker::Sync;

#[test]
fn types_are_send_syncResult() {
    fn assert_send_sync<T: Send + Sync + 'static>() {}
    assert_send_sync::<ResultKind>();
    assert_send_sync::<HitResult>();
    assert_send_sync::<TaskResult>();
}
