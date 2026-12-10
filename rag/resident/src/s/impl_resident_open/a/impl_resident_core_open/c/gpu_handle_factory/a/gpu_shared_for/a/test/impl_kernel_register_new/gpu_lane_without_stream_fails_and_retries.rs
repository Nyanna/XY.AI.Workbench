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
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::gpu_rig_fn::gpu_rig;
use std::result::Result::Err;
use std::string::ToString;
use std::sync::atomic::Ordering;

#[test]
fn gpu_lane_without_stream_fails_and_retries() {
    let r = gpu_rig();
    r.factory.stream.store(false, Ordering::SeqCst);
    let err = r.core.activate().unwrap_err();
    assert_eq!(
        err, SubengineError::LaneWithoutStream { kind : LaneKind::Query } .to_string()
    );
    assert!(err.contains("ohne Stream"));
    assert!(! r.core.is_active());
    assert_eq!(
        r.core.with_lane(LaneKind::Query, | _ | ()), Err(SubengineError::NotActive)
    );
    r.factory.stream.store(true, Ordering::SeqCst);
    r.core.activate().unwrap();
    assert!(r.core.is_active());
    assert!(r.core.with_lane(LaneKind::Query, | l | l.stream().is_some()).unwrap());
}
