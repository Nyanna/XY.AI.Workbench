use crate::a::alloc_granule::ALLOC_GRANULE;
use crate::b::backend_error_memory::BackendErrorMemory;
use crate::c::rounded_len::rounded_len::rounded_len;
use std::result::Result::Ok;

#[test]
fn rounded_len_handles_largest_valid_size() {
    let max = u64::MAX / ALLOC_GRANULE * ALLOC_GRANULE;
    assert_eq!(rounded_len(max, 1), Ok(max));
}
