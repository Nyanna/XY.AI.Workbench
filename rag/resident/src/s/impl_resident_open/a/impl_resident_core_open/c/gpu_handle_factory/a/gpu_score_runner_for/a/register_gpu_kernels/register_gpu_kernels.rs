use crate::a::arch_level::ArchLevel;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_score_runner_for::a::register_gpu_kernels::a::dense_dot_body::DENSE_DOT_BODY;
use crate::a::d_type::DTypeD;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_score_runner_for::a::register_gpu_kernels::a::entry_dense_dot::ENTRY_DENSE_DOT;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_score_runner_for::a::register_gpu_kernels::a::entry_fused_maxsim::ENTRY_FUSED_MAXSIM;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_score_runner_for::a::register_gpu_kernels::a::fused_maxsim_body::FUSED_MAXSIM_BODY;
use crate::b::gpu_dtypes::GPU_DTYPES;
use crate::a::kernel_dense_dot::KERNEL_DENSE_DOT;
use crate::a::kernel_fused_maxsim::KERNEL_FUSED_MAXSIM;
use crate::a::kernel_error::KernelError;
use crate::g::kernel_register::KernelRegister;
use crate::b::kernel_source::KernelSource;
use std::option::Option::None;
use std::result::Result;

/// Registers the `dense_dot` and `fused_maxsim` JIT sources; a second call fails with the
/// register's duplicate-name error.
pub(crate) fn register_gpu_kernels(register: &KernelRegister) -> Result<(), KernelError> {
    register
        .register_source(KernelSource {
            name: KERNEL_DENSE_DOT,
            body: DENSE_DOT_BODY,
            entry: ENTRY_DENSE_DOT,
            dtypes: GPU_DTYPES,
            precompiled: None,
        })?;
    register
        .register_source(KernelSource {
            name: KERNEL_FUSED_MAXSIM,
            body: FUSED_MAXSIM_BODY,
            entry: ENTRY_FUSED_MAXSIM,
            dtypes: GPU_DTYPES,
            precompiled: None,
        })
}
