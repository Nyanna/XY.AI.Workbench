use crate::b::compute_path::ComputePath;
use crate::a::d_type_d::DTypeD;
use crate::a::execution_environment::ExecutionEnvironment;
use crate::e::kernel_provider::KernelProvider;
use crate::a::resource_kind::ResourceKind;
use crate::e::resource_requirements::ResourceRequirements;
use crate::i::subengine_core::SubengineCore;
use crate::b::subengine_error::SubengineError;

impl SubengineCore {
    pub(crate) fn scorer_kernel_resident(&self) -> bool {
        let req = ResourceRequirements::new(
            ResourceKind::Scorer,
            ExecutionEnvironment::Any,
        );
        self.select_path(&req)
            .is_ok_and(|path| self.kernels.is_resident(&path.kernel, path.dtype))
    }
}
