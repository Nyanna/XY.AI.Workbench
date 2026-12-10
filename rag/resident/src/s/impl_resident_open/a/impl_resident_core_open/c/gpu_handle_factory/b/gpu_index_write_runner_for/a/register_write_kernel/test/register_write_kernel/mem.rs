use crate::c::access_region::AccessRegion;
#[cfg(test)]
use crate::k::fixture_or_skip::a::bytes::a::mem_backend_embedding::MemBackendEmbedding;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::register_write_kernel::register_write_kernel::tests::mem_with::mem_with;
use std::option::Option::None;
use std::sync::Arc;

pub(crate) fn mem(len: usize) -> (AccessRegion, Arc<MemBackendEmbedding>) {
    mem_with(len, None)
}
