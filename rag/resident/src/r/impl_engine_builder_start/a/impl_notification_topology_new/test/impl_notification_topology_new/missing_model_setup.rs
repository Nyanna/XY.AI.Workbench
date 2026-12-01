use crate::a::d_type::DType;
use crate::c::model_descriptor::ModelDescriptor;
use crate::k::impl_cpu_subengine_register_model::a::model_setup::ModelSetup;
#[cfg(test)]
use crate::r::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::setup_cpu::setupCpu;
use std::path::Path;

pub(crate) fn missing_model_setup() -> ModelSetup {
    setupCpu(
        ModelDescriptor::e5_small_default(
            Path::new("/nonexistent/cpu_subengine_model"),
            DType::F16,
        ),
    )
}
