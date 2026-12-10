use crate::a::access_error::AccessError;
use crate::c::access_region::AccessRegion;
#[cfg(test)]
use crate::g::materialize::a::impl_tensor_ref_end_bytes::tests::mem_backend_memory::MemBackendMemory;
#[cfg(test)]
use crate::g::materialize::a::impl_tensor_ref_end_bytes::tests::region_memory::regionMemory;

#[test]
fn out_of_bounds_read_does_not_call_backend() {
    let (r, b) = regionMemory(4);
    let mut out = [0u8; 3];
    let err = r.read(2, &mut out).unwrap_err();
    assert_eq!(err, AccessError::OutOfBounds { offset : 2, len : 3, region_len : 4 });
    assert_eq!(b.calls(), 0);
}
