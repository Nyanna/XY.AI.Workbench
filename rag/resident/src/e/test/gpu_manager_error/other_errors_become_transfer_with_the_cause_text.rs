use crate::e::gpu_manager_error::GpuManagerError;
use crate::b::index_error::IndexError;
use crate::a::index_id::IndexId;
use crate::a::index_op_error::IndexOpError;
use crate::b::manager_error::ManagerError;
use crate::d::segment_arena_error::SegmentArenaError;
use std::clone::Clone;
use std::convert::From;
use std::string::ToString;
use crate::b::index_error::IndexError::NotFound;
use crate::b::manager_error::ManagerError::IndexUnavailable;
use crate::d::segment_arena_error::SegmentArenaError::StaleRegion;
use crate::e::gpu_manager_error::GpuManagerError::Arena;
use crate::e::gpu_manager_error::GpuManagerError::UnknownSegment;

#[test]
fn other_errors_become_transfer_with_the_cause_text() {
    let e = UnknownSegment(4);
    assert_eq!(IndexOpError::from(e.clone()), IndexOpError::Transfer(e.to_string()));
    let e = Arena(StaleRegion);
    assert_eq!(IndexOpError::from(e.clone()), IndexOpError::Transfer(e.to_string()));
    let e = NotFound;
    assert_eq!(IndexOpError::from(e.clone()), IndexOpError::Transfer(e.to_string()));
    let e = IndexUnavailable {
        index_id: IndexId::new("x"),
    };
    assert_eq!(IndexOpError::from(e.clone()), IndexOpError::Transfer(e.to_string()));
}
