use crate::a::d_type::DType;
use crate::c::model_descriptor::ModelDescriptor;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::model_setup::ModelSetup;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::cpu_handle_factory::b::impl_cpu_subengine_config_new::tests::setup_cpu::setupCpu;
use std::path::Path;

pub(crate) fn missing_model_setup() -> ModelSetup {
    setupCpu(
        ModelDescriptor::e5_small_default(
            Path::new("/nonexistent/cpu_subengine_model"),
            DType::F16,
        ),
    )
}
