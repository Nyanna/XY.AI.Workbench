use crate::a::access_error::AccessError;
use crate::c::access_region::AccessRegion;
#[cfg(test)]
use crate::g::materialize::a::impl_tensor_ref_end_bytes::tests::mem_backend_memory::MemBackendMemory;
#[cfg(test)]
use crate::g::materialize::a::impl_tensor_ref_end_bytes::tests::region_memory::regionMemory;

#[test]
fn zero_length_access_is_noop_without_backend_call() {
    let (r, b) = regionMemory(4);
    r.read(4, &mut []).unwrap();
    r.write(0, &[]).unwrap();
    r.write(4, &[]).unwrap();
    assert_eq!(b.calls(), 0);
}
