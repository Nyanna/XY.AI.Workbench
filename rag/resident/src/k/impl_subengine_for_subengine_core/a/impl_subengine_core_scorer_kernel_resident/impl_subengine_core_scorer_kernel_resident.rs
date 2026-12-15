use crate::b::compute_path::ComputePath;
use crate::a::d_type::DTypeD;
use crate::a::execution_environment::ExecutionEnvironment;
use crate::e::kernel_provider::KernelProvider;
use crate::a::resource_kind::ResourceKind;
use crate::e::resource_requirements::ResourceRequirements;
use crate::i::subengine_core::SubengineCore;
use crate::b::subengine_error::SubengineError;
use crate::a::execution_environment::ExecutionEnvironment::Any;
use crate::a::resource_kind::ResourceKind::Scorer;

impl SubengineCore {
    pub(crate) fn scorer_kernel_resident(&self) -> bool {
        let req = ResourceRequirements::new(
            Scorer,
            Any,
        );
        self.select_path(&req)
            .is_ok_and(|path| self.kernels.is_resident(&path.kernel, path.dtype))
    }
}
