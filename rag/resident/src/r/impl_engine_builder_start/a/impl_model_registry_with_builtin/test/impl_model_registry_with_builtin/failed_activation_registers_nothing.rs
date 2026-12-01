use crate::a::lane_kind::LaneKind;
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
use crate::a::lock::lock;
use std::ops::DerefMut;
use std::option::Option::Some;

#[test]
fn failed_activation_registers_nothing() {
    let r = gpu_rig();
    r.core.adopt_scorer();
    *lock(&r.factory.fail) = Some(LaneKind::Query);
    assert!(r.core.activate().is_err());
    assert!(r.regs.entries(QueueKind::Gpu).is_empty());
    assert!(r.regs.entries(QueueKind::Shared).is_empty());
}
