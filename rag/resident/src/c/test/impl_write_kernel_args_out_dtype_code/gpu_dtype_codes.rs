use crate::a::addr::Addr;
use crate::a::d_type::DType;
use crate::b::write_kernel_args::WriteKernelArgs;

#[test]
fn gpu_dtype_codes() {
    let mut a = WriteKernelArgs {
        num_vectors: 1,
        dim: 1,
        normalize: false,
        out_dtype: DType::F32,
        dst: Addr(0),
    };
    assert_eq!(a.out_dtype_code(), 0);
    a.out_dtype = DType::F16;
    assert_eq!(a.out_dtype_code(), 1);
    a.out_dtype = DType::BF16;
    assert_eq!(a.out_dtype_code(), 2);
}
