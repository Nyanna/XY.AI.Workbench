use crate::f::segment_writer::SegmentWriter;
use std::marker::Send;
use std::marker::Sync;

#[test]
fn segment_writer_is_send_sync() {
    fn check<T: Send + Sync>() {}
    check::<SegmentWriter>();
}
