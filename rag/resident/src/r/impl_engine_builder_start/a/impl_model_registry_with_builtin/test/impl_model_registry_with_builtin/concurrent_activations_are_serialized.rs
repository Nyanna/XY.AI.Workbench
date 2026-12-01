use crate::a::queue_kind::QueueKind;
use crate::h::queue_registrations::QueueRegistrations;
use crate::g::registration::Registration;
#[cfg(test)]
use crate::r::impl_engine_builder_start::a::impl_model_registry_with_builtin::impl_model_registry_with_builtin::tests::rig_subengine::RigSubengine;
use crate::f::subengine::Subengine;
use crate::i::subengine_core::SubengineCore;
#[cfg(test)]
use crate::r::impl_engine_builder_start::a::impl_model_registry_with_builtin::impl_model_registry_with_builtin::tests::test_factory::TestFactory;
#[cfg(test)]
use crate::r::impl_engine_builder_start::a::impl_model_registry_with_builtin::impl_model_registry_with_builtin::tests::gpu_rig_fn::gpu_rig;
use std::sync::atomic::Ordering;
use std::thread;

#[test]
fn concurrent_activations_are_serialized() {
    let r = gpu_rig();
    r.factory.delay_ms.store(20, Ordering::SeqCst);
    r.core.adopt_scorer();
    thread::scope(|s| {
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
