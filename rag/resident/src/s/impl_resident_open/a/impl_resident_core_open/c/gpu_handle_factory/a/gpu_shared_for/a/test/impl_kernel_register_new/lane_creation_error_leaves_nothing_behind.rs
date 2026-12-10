use crate::a::lane_kind::LaneKind;
use crate::a::queue_kind::QueueKind;
use crate::h::queue_registrations::QueueRegistrations;
use crate::g::registration::Registration;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::rig_subengine::RigSubengine;
use crate::f::subengine::Subengine;
use crate::i::subengine_core::SubengineCore;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::test_factory::TestFactory;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::gpu_rig_fn::gpu_rig;
use crate::a::lock::lock;
use std::ops::DerefMut;
use std::option::Option::None;
use std::option::Option::Some;
use std::sync::atomic::Ordering;

#[test]
fn lane_creation_error_leaves_nothing_behind() {
    let r = gpu_rig();
    *lock(&r.factory.fail) = Some(LaneKind::Insert);
    let err = r.core.activate().unwrap_err();
    assert_eq!(err, "Lane Insert nicht erstellbar: boom");
    assert!(! r.core.is_active());
    assert_eq!(r.factory.live_streams.load(Ordering::SeqCst), 0);
    assert!(r.regs.entries(QueueKind::Gpu).is_empty());
    *lock(&r.factory.fail) = None;
    r.core.activate().unwrap();
    assert_eq!(r.factory.live_streams.load(Ordering::SeqCst), 2);
}
