use crate::c::access_region::AccessRegion;
use crate::a::d_type::DType;
#[cfg(test)]
use crate::k::fixture_or_skip::a::bytes::a::mem_backend_embedding::MemBackendEmbedding;
use crate::a::normalization::Normalization;
use crate::d::output_error::OutputError;
use crate::b::pool_norm::PoolNorm;
use crate::f::write_embeddings::a::write_report::WriteReport;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::register_write_kernel::register_write_kernel::tests::mem::mem;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::register_write_kernel::register_write_kernel::tests::pn_embedding::pnEmbedding;
use crate::f::write_embeddings::write_embeddings::write_embeddings;
use std::sync::atomic::Ordering;

#[test]
fn host_incompatible_dtype_touches_nothing() {
    for d in [DType::U8, DType::U32, DType::I64] {
        let (r, b) = mem(64);
        let mut v = vec![3.0f32, 4.0, 5.0];
        let e = write_embeddings(&r, 0, &mut v, &pnEmbedding(Normalization::L2, 3), d)
            .unwrap_err();
        assert_eq!(e, OutputError::Incompatible(d));
        assert_eq!(v, vec![3.0, 4.0, 5.0]);
        assert_eq!(b.writes.load(Ordering::SeqCst), 0);
        let mut bad_shape = vec![1.0f32; 4];
        let e = write_embeddings(&r, 0, &mut bad_shape, &pnEmbedding(Normalization::L2, 3), d)
            .unwrap_err();
        assert_eq!(e, OutputError::Incompatible(d));
    }
}
