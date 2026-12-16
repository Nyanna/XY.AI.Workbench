use crate::c::access_region::AccessRegion;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::mem_backend_embedding::MemBackendEmbedding;
use std::clone::Clone;
use std::option::Option;
use std::string::ToString;
use std::sync::Arc;
use std::sync::Mutex;
use std::sync::atomic::AtomicUsize;

pub(crate) fn mem_with(len: usize, fail: Option<&str>) -> (AccessRegion, Arc<MemBackendEmbedding>) {
    let b = Arc::new(MemBackendEmbedding {
        data: Mutex::new(vec![0xAA; len]),
        writes: AtomicUsize::new(0),
        fail: fail.map(str::to_string),
    });
    (AccessRegion::new(b.clone()), b)
}
