use crate::e::lane::Lane;
use crate::a::lane_kind::LaneKind;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::rig_subengine::RigSubengine;
use crate::f::subengine::Subengine;
use crate::i::subengine_core::SubengineCore;
use crate::b::subengine_error::SubengineError;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::gpu_rig_fn::gpu_rig;
use std::panic::AssertUnwindSafe;
use std::panic::catch_unwind;
use std::result::Result::Ok;

#[test]
fn lane_state_is_exclusive_and_survives_a_panic() {
    let r = gpu_rig();
    r.core.activate().unwrap();
    r.core
        .with_lane(
            LaneKind::Query,
            |l| {
                l.params_mut()[1] = 5;
                l.ensure_workspace(64);
                l.workspace_mut()[0] = 3;
            },
        )
        .unwrap();
    let caught = catch_unwind(
        AssertUnwindSafe(|| {
            let _ = r
                .core
                .with_lane(
                    LaneKind::Query,
                    |_: &mut Lane| {
                        panic!("closure failure");
                    },
                );
        }),
    );
    assert!(caught.is_err());
    let state = r.core.with_lane(LaneKind::Query, |l| (l.params()[1], l.workspace()[0]));
    assert_eq!(state, Ok((5, 3)));
}
