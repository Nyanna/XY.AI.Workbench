use crate::a::d_type_d::DTypeD;
use crate::c::model_descriptor::ModelDescriptor;
use crate::d::model_setup::ModelSetup;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::setup_cpu::setupCpu;
use std::path::Path;

pub(crate) fn missing_model_setup() -> ModelSetup {
    setupCpu(
        ModelDescriptor::e5_small_default(
            Path::new("/nonexistent/cpu_subengine_model"),
            DTypeD::F16,
        ),
    )
}
