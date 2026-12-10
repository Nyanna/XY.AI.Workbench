use crate::e::lane::Lane;
use crate::a::lane_kind::LaneKind;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::rig_subengine::RigSubengine;
use crate::f::subengine::Subengine;
use crate::i::subengine_core::SubengineCore;
use crate::b::subengine_error::SubengineError;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::test_factory::TestFactory;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::cpu_rig::cpu_rig;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::sync::atomic::Ordering;

#[test]
fn activate_creates_each_lane_once_and_is_idempotent() {
    let r = cpu_rig();
    assert_eq!(
        r.core.with_lane(LaneKind::Query, | _ | ()), Err(SubengineError::NotActive)
    );
    r.core.activate().unwrap();
    r.core.activate().unwrap();
    assert!(r.core.is_active());
    assert_eq!(r.factory.calls.load(Ordering::SeqCst), 2);
    assert_eq!(r.core.with_lane(LaneKind::Insert, | l | l.kind()), Ok(LaneKind::Insert));
    assert_eq!(
        r.core.with_lane(LaneKind::CopyH2D, | _ | ()),
        Err(SubengineError::UnknownLane(LaneKind::CopyH2D))
    );
}
