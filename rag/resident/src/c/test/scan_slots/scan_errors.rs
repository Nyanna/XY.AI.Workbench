use crate::b::cpu_compute_error::CpuComputeError;
use crate::a::shape_source::ShapeSource;
use crate::c::scan_slots::scan_slots;
use std::option::Option::Some;
use std::result::Result::Err;
use std::result::Result::Ok;

#[test]
fn scan_errors() {
    let q: &[f32] = &[1.0, 2.0];
    let bad: &[f32] = &[1.0, 2.0, 3.0];
    let slots = [Some(q), Some(bad)];
    assert_eq!(scan_slots(& [q], & slots, 0..2, 0), Err(CpuComputeError::InvalidDim));
    assert_eq!(
        scan_slots(& [q], & slots, 0..3, 2), Err(CpuComputeError::RangeOutOfBounds {
        start : 0, end : 3, slots : 2 })
    );
    assert_eq!(
        scan_slots(& [bad], & slots, 0..2, 2), Err(CpuComputeError::Shape { what :
        ShapeSource::Query(0), len : 3, dim : 2 })
    );
    assert_eq!(
        scan_slots(& [q], & slots, 0..2, 2), Err(CpuComputeError::Shape { what :
        ShapeSource::Slot(1), len : 3, dim : 2 })
    );
    assert_eq!(scan_slots(& [], & slots, 1..1, 2), Ok(vec![]));
}
