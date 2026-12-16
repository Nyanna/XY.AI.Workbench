use crate::a::model_id::ModelId;
use crate::a::queue_kind::QueueKind;
use crate::h::queue_registrations::QueueRegistrations;
use crate::g::registration::Registration;
use crate::e::resource_requirements::ResourceRequirements;
use crate::r::gpu_handle_factory_with_scoring::a::build_gpu_handle::a::gpu_shared_for::a::impl_kernel_register_new::tests::rig_subengine::RigSubengine;
use crate::f::subengine::Subengine;
use crate::i::subengine_core::SubengineCore;
use crate::r::gpu_handle_factory_with_scoring::a::build_gpu_handle::a::gpu_shared_for::a::impl_kernel_register_new::tests::cpu_rig::cpu_rig;
use crate::a::execution_environment::ExecutionEnvironment::Any;
use crate::a::resource_kind::ResourceKind::Encoder;

#[test]
fn unmatched_announcements_are_not_an_error() {
    let r = cpu_rig();
    r.core
        .announce(
            &ResourceRequirements::new(Encoder, Any)
                .with_model(ModelId::new("nobody-owns-this")),
        );
    assert!(r.core.activate().is_ok());
    assert!(r.regs.entries(QueueKind::Cpu).is_empty());
}
