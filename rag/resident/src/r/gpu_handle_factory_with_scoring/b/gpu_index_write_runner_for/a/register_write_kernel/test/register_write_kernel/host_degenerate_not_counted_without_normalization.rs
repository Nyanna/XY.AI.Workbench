use crate::c::access_region::AccessRegion;
use crate::a::d_type_d::DTypeD;
use crate::k::fixture_or_skip::a::bytes::a::mem_backend_embedding::MemBackendEmbedding;
use crate::a::normalization::Normalization;
use crate::d::output_error::OutputError;
use crate::b::pool_norm::PoolNorm;
use crate::f::write_embeddings::a::write_report::WriteReport;
use crate::r::gpu_handle_factory_with_scoring::b::gpu_index_write_runner_for::a::register_write_kernel::register_write_kernel::tests::mem::mem;
use crate::r::gpu_handle_factory_with_scoring::b::gpu_index_write_runner_for::a::register_write_kernel::register_write_kernel::tests::pn_embedding::pnEmbedding;
use crate::f::write_embeddings::write_embeddings::write_embeddings;

#[test]
fn host_degenerate_not_counted_without_normalization() {
    let (r, _b) = mem(16);
    let mut v = vec![0.0f32; 4];
    let rep = write_embeddings(&r, 0, &mut v, &pnEmbedding(Normalization::None, 2), DTypeD::F32)
        .unwrap();
    assert_eq!(rep.degenerate_count, 0);
}
