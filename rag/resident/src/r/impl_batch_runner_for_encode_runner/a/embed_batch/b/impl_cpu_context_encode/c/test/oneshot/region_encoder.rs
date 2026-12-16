use crate::c::access_region::AccessRegion;
use crate::r::impl_batch_runner_for_encode_runner::a::embed_batch::b::impl_cpu_context_encode::c::oneshot::tests::mem_backend_encoder::MemBackendEncoder;
use std::sync::Arc;
use std::sync::Mutex;

pub(crate) fn regionEncoder(len: usize) -> AccessRegion {
    AccessRegion::new(Arc::new(MemBackendEncoder(Mutex::new(vec![0; len]))))
}
