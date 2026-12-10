use crate::a::access_error::AccessError;
use crate::c::access_region::AccessRegion;
#[cfg(test)]
use crate::g::materialize::a::impl_tensor_ref_end_bytes::tests::mem_backend_memory::MemBackendMemory;
#[cfg(test)]
use crate::g::materialize::a::impl_tensor_ref_end_bytes::tests::region_memory::regionMemory;
use std::clone::Clone;

#[test]
fn read_your_writes_through_clone() {
    let (r, _) = regionMemory(8);
    let c = r.clone();
    r.write(0, &[9, 8, 7]).unwrap();
    let mut out = [0u8; 3];
    c.read(0, &mut out).unwrap();
    assert_eq!(out, [9, 8, 7]);
    assert!(r.same_region(& c));
}
