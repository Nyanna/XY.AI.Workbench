use crate::a::state_snapshot::StateSnapshot;
use crate::c::write_pointer_region::WritePointerRegion;
use crate::c::write_result::WriteResult;
use crate::a::write_state::WriteState;
use std::marker::Send;
use std::marker::Sync;

#[test]
fn types_are_send_syncWrite() {
    fn assert_send_sync<T: Send + Sync + 'static>() {}
    assert_send_sync::<WriteState>();
    assert_send_sync::<WritePointerRegion>();
    assert_send_sync::<WriteResult>();
    assert_send_sync::<StateSnapshot>();
}
