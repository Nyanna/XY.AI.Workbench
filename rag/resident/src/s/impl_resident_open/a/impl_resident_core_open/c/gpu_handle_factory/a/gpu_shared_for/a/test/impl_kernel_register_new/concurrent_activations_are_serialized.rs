use crate::a::queue_kind::QueueKind;
use crate::h::queue_registrations::QueueRegistrations;
use crate::g::registration::Registration;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::rig_subengine::RigSubengine;
use crate::f::subengine::Subengine;
use crate::i::subengine_core::SubengineCore;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::test_factory::TestFactory;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::gpu_rig_fn::gpu_rig;
use std::sync::atomic::Ordering;
use std::thread;
use std::sync::atomic::Ordering::SeqCst;
use std::thread::scope;

#[test]
fn concurrent_activations_are_serialized() {
    let r = gpu_rig();
    r.factory.delay_ms.store(20, SeqCst);
    r.core.adopt_scorer();
    scope(|s| {
        for _ in 0..8 {
            s.spawn(|| {
                r.core.activate().unwrap();
                assert!(r.core.is_active());
            });
        }
    });
    assert_eq!(r.factory.created.load(Ordering::SeqCst), 2);
    assert_eq!(r.regs.entries(QueueKind::Gpu).len(), 1);
    assert_eq!(r.regs.entries(QueueKind::Shared).len(), 1);
}
