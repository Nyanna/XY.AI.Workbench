use crate::a::addr::Addr;
use crate::a::d_type_d::DTypeD;
use crate::b::write_kernel_args::WriteKernelArgs;
use crate::g::impl_write_kernel_launcher_for_driver_write_launcher::a::write_kernel_params::write_kernel_params;

#[test]
fn dtypes_without_a_kernel_branch_are_rejected() {
    for dtype in [DTypeD::U8, DTypeD::U32, DTypeD::I64] {
        let args = WriteKernelArgs {
            num_vectors: 1,
            dim: 4,
            normalize: false,
            out_dtype: dtype,
            dst: Addr(0),
        };
        assert!(write_kernel_params(0, &args).is_err(), "{dtype:?}");
    }
}
