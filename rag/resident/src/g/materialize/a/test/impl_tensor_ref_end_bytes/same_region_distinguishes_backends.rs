use crate::c::access_region::AccessRegion;
use crate::g::materialize::a::impl_tensor_ref_end_bytes::tests::mem_backend_memory::MemBackendMemory;
use crate::g::materialize::a::impl_tensor_ref_end_bytes::tests::region_memory::regionMemory;

#[test]
fn same_region_distinguishes_backends() {
    let (a, _) = regionMemory(4);
    let (b, _) = regionMemory(4);
    assert!(! a.same_region(& b));
}
