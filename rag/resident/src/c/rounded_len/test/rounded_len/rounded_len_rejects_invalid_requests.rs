use crate::a::alloc_granule::ALLOC_GRANULE;
use crate::b::backend_error_memory::BackendErrorMemory;
use crate::c::rounded_len::a::max_align_memory::MAX_ALIGNMemory;
use crate::c::rounded_len::rounded_len::rounded_len;
use std::result::Result::Err;
use crate::b::backend_error_memory::BackendErrorMemory::AllocationFailed;

#[test]
fn rounded_len_rejects_invalid_requests() {
    let bad = Err(AllocationFailed);
    assert_eq!(rounded_len(0, 1), bad);
    assert_eq!(rounded_len(8, 0), bad);
    assert_eq!(rounded_len(8, 3), bad);
    assert_eq!(rounded_len(8, MAX_ALIGNMemory * 2), bad);
    assert_eq!(rounded_len(u64::MAX, 1), bad);
    assert_eq!(rounded_len(u64::MAX - ALLOC_GRANULE + 2, 1), bad);
}
