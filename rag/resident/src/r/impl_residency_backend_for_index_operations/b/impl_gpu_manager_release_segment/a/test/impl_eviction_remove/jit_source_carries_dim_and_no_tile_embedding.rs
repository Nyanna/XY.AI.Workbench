use crate::b::compile_request::CompileRequest;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::captured_source::captured_source;

#[test]
fn jit_source_carries_dim_and_no_tileEmbedding() {
    let req = captured_source(384);
    assert!(req.source.contains("#define DIM 384"));
    assert!(! req.source.contains("#define TILE"));
    assert!(req.source.contains("typedef float T;"));
    assert!(req.source.contains("embedding_write"));
}
