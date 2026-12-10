use crate::c::access_region::AccessRegion;
#[cfg(test)]
use crate::g::materialize::a::impl_tensor_ref_end_bytes::tests::mem_backend_memory::MemBackendMemory;
use std::clone::Clone;
use std::sync::Arc;

pub(crate) fn regionMemory(len: usize) -> (AccessRegion, Arc<MemBackendMemory>) {
    let b = MemBackendMemory::new(len);
    (AccessRegion::new(b.clone()), b)
}
