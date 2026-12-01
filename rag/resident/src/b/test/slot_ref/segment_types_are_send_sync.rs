use crate::a::segment_id::SegmentId;
use crate::b::slot_ref::SlotRef;
use std::marker::Send;
use std::marker::Sync;

#[test]
fn segment_types_are_send_sync() {
    fn check<T: Send + Sync>() {}
    check::<SegmentId>();
    check::<SlotRef>();
}
