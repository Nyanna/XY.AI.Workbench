use crate::c::access_region::AccessRegion;
#[cfg(test)]
use crate::g::materialize::a::impl_tensor_ref_end_bytes::tests::mem_backend_memory::MemBackendMemory;
#[cfg(test)]
use crate::g::materialize::a::impl_tensor_ref_end_bytes::tests::region_memory::regionMemory;

#[test]
fn region_len_and_is_empty() {
    let (r, _) = regionMemory(8);
    assert_eq!(r.len(), 8);
    assert!(! r.is_empty());
    let (e, _) = regionMemory(0);
    assert!(e.is_empty());
}
