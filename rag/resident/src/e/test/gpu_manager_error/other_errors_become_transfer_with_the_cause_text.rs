use crate::e::gpu_manager_error::GpuManagerError;
use crate::b::index_error::IndexError;
use crate::a::index_id::IndexId;
use crate::a::index_op_error::IndexOpError;
use crate::b::manager_error::ManagerError;
use crate::d::segment_arena_error::SegmentArenaError;
use std::clone::Clone;
use std::convert::From;
use std::string::ToString;

#[test]
fn other_errors_become_transfer_with_the_cause_text() {
    let e = GpuManagerError::UnknownSegment(4);
    assert_eq!(IndexOpError::from(e.clone()), IndexOpError::Transfer(e.to_string()));
    let e = GpuManagerError::Arena(SegmentArenaError::StaleRegion);
    assert_eq!(IndexOpError::from(e.clone()), IndexOpError::Transfer(e.to_string()));
    let e = IndexError::NotFound;
    assert_eq!(IndexOpError::from(e.clone()), IndexOpError::Transfer(e.to_string()));
    let e = ManagerError::IndexUnavailable {
        index_id: IndexId::new("x"),
    };
    assert_eq!(IndexOpError::from(e.clone()), IndexOpError::Transfer(e.to_string()));
}
