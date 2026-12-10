use crate::b::compile_request::CompileRequest;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::register_write_kernel::register_write_kernel::tests::captured_source::captured_source;

#[test]
fn jit_source_carries_dim_and_no_tileEmbedding() {
    let req = captured_source(384);
    assert!(req.source.contains("#define DIM 384"));
    assert!(! req.source.contains("#define TILE"));
    assert!(req.source.contains("typedef float T;"));
    assert!(req.source.contains("embedding_write"));
}
