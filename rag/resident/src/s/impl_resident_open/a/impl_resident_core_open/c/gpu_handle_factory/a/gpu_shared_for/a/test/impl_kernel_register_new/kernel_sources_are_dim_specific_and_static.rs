use crate::i::impl_gpu_kernels_run::a::block_threads::BLOCK_THREADS;
use crate::b::compile_request::CompileRequest;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_score_runner_for::a::register_gpu_kernels::a::dense_dot_body::DENSE_DOT_BODY;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_score_runner_for::a::register_gpu_kernels::a::entry_dense_dot::ENTRY_DENSE_DOT;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_score_runner_for::a::register_gpu_kernels::a::entry_fused_maxsim::ENTRY_FUSED_MAXSIM;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_score_runner_for::a::register_gpu_kernels::a::fused_maxsim_body::FUSED_MAXSIM_BODY;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::requested_sources::requested_sources;

#[test]
fn kernel_sources_are_dim_specific_and_static() {
    let sources = requested_sources::<384>();
    assert_eq!(sources.len(), 4);
    for req in &sources {
        let s = &req.source;
        assert!(s.contains("#define DIM 384"));
        assert!(! s.contains("TILE"));
        assert!(! s.contains("extern __shared__"));
        assert!(! s.contains("extern  __shared__"));
        assert!(s.contains("extern \"C\" __global__"));
        assert!(s.contains("atom.add.release.sys.u64"));
        assert!(s.contains("__threadfence()"));
    }
    assert!(DENSE_DOT_BODY.contains("__shared__ float sums[4]"));
    assert!(! DENSE_DOT_BODY.contains("extern __shared__"));
    assert!(! FUSED_MAXSIM_BODY.contains("extern __shared__"));
    assert!(DENSE_DOT_BODY.contains(ENTRY_DENSE_DOT));
    assert!(FUSED_MAXSIM_BODY.contains(ENTRY_FUSED_MAXSIM));
    assert!(DENSE_DOT_BODY.contains(& format!("#define BLOCK_THREADS {BLOCK_THREADS}")));
}
