use crate::c::access_region::AccessRegion;
use crate::a::d_type::DTypeD;
use crate::tests::fixture_or_skip::a::bytes::a::mem_backend_embedding::MemBackendEmbedding;
use crate::a::normalization::Normalization;
use crate::d::output_error::OutputError;
use crate::b::pool_norm::PoolNorm;
use crate::a::pool_norm_error::PoolNormError;
use crate::f::write_embeddings::a::write_report::WriteReport;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::register_write_kernel::register_write_kernel::tests::mem::mem;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::register_write_kernel::register_write_kernel::tests::pn_embedding::pnEmbedding;
use crate::f::write_embeddings::write_embeddings::write_embeddings;
use std::sync::atomic::Ordering;
use crate::a::normalization::Normalization::None;

#[test]
fn host_shape_mismatch_is_a_pool_norm_error() {
    let (r, b) = mem(64);
    let mut v = vec![1.0f32; 5];
    let e = write_embeddings(&r, 0, &mut v, &pnEmbedding(Normalization::L2, 2), DTypeD::F32)
        .unwrap_err();
    assert!(matches!(e, OutputError::PoolNorm(PoolNormError::ShapeMismatch(_))));
    assert_eq!(b.writes.load(Ordering::SeqCst), 0);
    assert_eq!(v, vec![1.0f32; 5]);
    let e = write_embeddings(&r, 0, &mut v, &pnEmbedding(None, 2), DTypeD::F32)
        .unwrap_err();
    assert!(matches!(e, OutputError::PoolNorm(PoolNormError::ShapeMismatch(_))));
}
