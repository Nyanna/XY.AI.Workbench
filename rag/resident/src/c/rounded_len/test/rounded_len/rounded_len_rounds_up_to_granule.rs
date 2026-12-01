use crate::a::alloc_granule::ALLOC_GRANULE;
use crate::b::backend_error_memory::BackendErrorMemory;
use crate::c::rounded_len::a::max_align_memory::MAX_ALIGNMemory;
use crate::c::rounded_len::rounded_len::rounded_len;
use std::result::Result::Ok;

#[test]
fn rounded_len_rounds_up_to_granule() {
    assert_eq!(rounded_len(1, 1), Ok(ALLOC_GRANULE));
    assert_eq!(rounded_len(ALLOC_GRANULE, 1), Ok(ALLOC_GRANULE));
    assert_eq!(rounded_len(ALLOC_GRANULE + 1, 8), Ok(2 * ALLOC_GRANULE));
    assert_eq!(rounded_len(1000, MAX_ALIGNMemory), Ok(1024));
}
