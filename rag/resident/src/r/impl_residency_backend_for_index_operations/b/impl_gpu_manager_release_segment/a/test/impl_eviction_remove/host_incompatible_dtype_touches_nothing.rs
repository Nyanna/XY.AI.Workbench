use crate::c::access_region::AccessRegion;
use crate::a::d_type_d::DTypeD;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::mem_backend_embedding::MemBackendEmbedding;
use crate::a::normalization::Normalization;
use crate::d::output_error::OutputError;
use crate::b::pool_norm::PoolNorm;
use crate::f::write_embeddings::a::write_report::WriteReport;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::mem::mem;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::pn_embedding::pnEmbedding;
use crate::f::write_embeddings::write_embeddings::write_embeddings;
use std::sync::atomic::Ordering;

#[test]
fn host_incompatible_dtype_touches_nothing() {
    for d in [DTypeD::U8, DTypeD::U32, DTypeD::I64] {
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
