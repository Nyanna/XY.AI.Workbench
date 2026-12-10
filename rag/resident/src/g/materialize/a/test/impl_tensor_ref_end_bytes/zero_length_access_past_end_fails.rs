use crate::a::access_error::AccessError;
use crate::c::access_region::AccessRegion;
#[cfg(test)]
use crate::g::materialize::a::impl_tensor_ref_end_bytes::tests::mem_backend_memory::MemBackendMemory;
#[cfg(test)]
use crate::g::materialize::a::impl_tensor_ref_end_bytes::tests::region_memory::regionMemory;

#[test]
fn zero_length_access_past_end_fails() {
    let (r, b) = regionMemory(4);
    let err = r.read(5, &mut []).unwrap_err();
    assert_eq!(err, AccessError::OutOfBounds { offset : 5, len : 0, region_len : 4 });
    assert!(r.write(usize::MAX, & []).is_err());
    assert_eq!(b.calls(), 0);
}
