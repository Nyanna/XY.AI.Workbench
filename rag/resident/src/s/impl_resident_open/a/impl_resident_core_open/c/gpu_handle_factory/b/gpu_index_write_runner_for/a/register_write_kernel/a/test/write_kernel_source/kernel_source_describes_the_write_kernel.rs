use crate::a::arch_level::ArchLevel;
use crate::a::d_type::DTypeD;
use crate::b::kernel_source::KernelSource;
use crate::a::write_kernel_name::WRITE_KERNEL_NAME;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::register_write_kernel::a::write_kernel_source::write_kernel_source;

#[test]
fn kernel_source_describes_the_write_kernel() {
    let s = write_kernel_source();
    assert_eq!(s.name, WRITE_KERNEL_NAME);
    assert_eq!(s.entry, "embedding_write");
    assert_eq!(s.dtypes, & [DTypeD::F32]);
    assert!(s.precompiled.is_none());
    let signature = "extern \"C\" __global__ void embedding_write(EmbeddingWriteParams p)";
    assert!(s.body.contains(signature));
    let params = [
        "struct EmbeddingWriteParams {",
        "    const T* src;",
        "    unsigned char* dst;",
        "    unsigned long long n;",
        "    unsigned int normalize;",
        "    unsigned int out_dtype;",
        "};",
    ]
        .join("\n");
    assert!(s.body.contains(& params));
    for used in ["DIM", "load_f", "warp_reduce_sum"] {
        assert!(s.body.contains(used), "{used}");
    }
    for banned in ["TILE", "__CUDA_ARCH__", "printf", "cuda_fp16", "__half"] {
        assert!(! s.body.contains(banned), "{banned}");
    }
}
