use crate::b::cpu_compute_error::CpuComputeError;
use crate::a::mask_value::MASK_VALUE;
use crate::a::shape_source::ShapeSource;
use crate::c::max_sim::max_sim;
use std::result::Result::Err;

#[test]
fn max_sim_values_and_errors() {
    let q = [1.0, 0.0, 0.0, 1.0];
    let d = [1.0, 0.0, 0.5, 0.5];
    assert_eq!(max_sim(& q, & d, 2).unwrap(), 1.5);
    assert_eq!(max_sim(& q, & [], 2).unwrap(), 2.0 * MASK_VALUE);
    assert_eq!(max_sim(& [], & [], 2).unwrap(), 0.0);
    assert_eq!(max_sim(& q, & d, 0), Err(CpuComputeError::InvalidDim));
    assert_eq!(
        max_sim(& [1.0, 2.0, 3.0], & d, 2), Err(CpuComputeError::Shape { what :
        ShapeSource::Query(0), len : 3, dim : 2 })
    );
    assert_eq!(
        max_sim(& q, & [1.0], 2), Err(CpuComputeError::Shape { what : ShapeSource::Doc,
        len : 1, dim : 2 })
    );
}
