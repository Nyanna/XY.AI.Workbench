use crate::a::access_error::AccessError;
use crate::c::access_region::AccessRegion;
#[cfg(test)]
use crate::g::materialize::a::impl_tensor_ref_end_bytes::tests::mem_backend_memory::MemBackendMemory;
#[cfg(test)]
use crate::g::materialize::a::impl_tensor_ref_end_bytes::tests::region_memory::regionMemory;

#[test]
fn out_of_bounds_write_leaves_bytes_untouched() {
    let (r, b) = regionMemory(4);
    let err = r.write(3, &[1, 1]).unwrap_err();
    assert!(matches!(err, AccessError::OutOfBounds { .. }));
    assert_eq!(b.calls(), 0);
    let mut out = [0xffu8; 4];
    r.read(0, &mut out).unwrap();
    assert_eq!(out, [0; 4]);
}
