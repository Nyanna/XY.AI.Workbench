use crate::a::execution_environment::ExecutionEnvironment;
use crate::a::model_id::ModelId;
use crate::a::queue_kind::QueueKind;
use crate::h::queue_registrations::QueueRegistrations;
use crate::g::registration::Registration;
use crate::a::resource_kind::ResourceKind;
use crate::e::resource_requirements::ResourceRequirements;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::rig_subengine::RigSubengine;
use crate::f::subengine::Subengine;
use crate::i::subengine_core::SubengineCore;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::test_factory::TestFactory;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::cpu_rig::cpu_rig;
use std::cmp::PartialEq;
use std::sync::atomic::Ordering;
use crate::a::execution_environment::ExecutionEnvironment::Any;
use crate::a::execution_environment::ExecutionEnvironment::CpuOnly;
use crate::a::resource_kind::ResourceKind::Encoder;
use crate::a::resource_kind::ResourceKind::Scorer;

#[test]
fn announce_only_records_deduplicated() {
    let r = cpu_rig();
    let a = ResourceRequirements::new(Encoder, Any)
        .with_model(ModelId::new("m"));
    let b = ResourceRequirements::new(
        Scorer,
        CpuOnly,
    );
    r.core.announce(&a);
    r.core.announce(&b);
    r.core.announce(&a);
    assert!(r.core.pending_announcements() == vec![a, b]);
    assert_eq!(r.factory.calls.load(Ordering::SeqCst), 0);
    assert!(r.regs.entries(QueueKind::Cpu).is_empty());
    assert!(! r.core.is_active());
    r.core.activate().unwrap();
    assert!(r.core.pending_announcements().is_empty());
}
