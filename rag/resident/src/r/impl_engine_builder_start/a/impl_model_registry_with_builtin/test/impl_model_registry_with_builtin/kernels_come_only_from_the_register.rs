use crate::b::compute_path::ComputePath;
use crate::a::d_type::DType;
use crate::c::gpu_kernel::GpuKernel;
use crate::d::kernel::Kernel;
use crate::a::kernel_error::KernelError;
#[cfg(test)]
use crate::r::impl_engine_builder_start::a::impl_model_registry_with_builtin::impl_model_registry_with_builtin::tests::rig_subengine::RigSubengine;
use crate::i::subengine_core::SubengineCore;
use crate::b::subengine_error::SubengineError;
#[cfg(test)]
use crate::r::impl_engine_builder_start::a::impl_model_registry_with_builtin::impl_model_registry_with_builtin::tests::gpu_rig_fn::gpu_rig;
#[cfg(test)]
use crate::r::impl_engine_builder_start::a::impl_model_registry_with_builtin::impl_model_registry_with_builtin::tests::scorer_path::scorer_path;
use std::option::Option::Some;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::string::ToString;

#[test]
fn kernels_come_only_from_the_register() {
    let r = gpu_rig();
    assert!(matches!(r.core.kernel(& scorer_path()), Ok(Kernel::Gpu(_))));
    let unknown = ComputePath {
        kernel: "nope".to_string(),
        ..scorer_path()
    };
    assert_eq!(
        r.core.kernel(& unknown).err(),
        Some(SubengineError::Kernel(KernelError::UnknownKernel("nope".to_string())))
    );
    let bf16 = ComputePath {
        dtype: DType::BF16,
        ..scorer_path()
    };
    assert!(
        matches!(r.core.kernel(& bf16),
        Err(SubengineError::Kernel(KernelError::Unavailable(_))))
    );
}
