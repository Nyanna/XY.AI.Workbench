use crate::e::lane::Lane;
use crate::a::lane_kind::LaneKind;
#[cfg(test)]
use crate::r::impl_engine_builder_start::a::impl_model_registry_with_builtin::impl_model_registry_with_builtin::tests::rig_subengine::RigSubengine;
use crate::f::subengine::Subengine;
use crate::i::subengine_core::SubengineCore;
use crate::b::subengine_error::SubengineError;
#[cfg(test)]
use crate::r::impl_engine_builder_start::a::impl_model_registry_with_builtin::impl_model_registry_with_builtin::tests::gpu_rig_fn::gpu_rig;
use std::sync::Barrier;
use std::thread;

#[test]
fn lanes_of_different_kinds_run_concurrently() {
    let r = gpu_rig();
    r.core.activate().unwrap();
    let barrier = Barrier::new(2);
    thread::scope(|s| {
        for kind in [LaneKind::Query, LaneKind::Insert] {
            let (core, barrier) = (&r.core, &barrier);
            s.spawn(move || {
                core.with_lane(
                        kind,
                        |_| {
                            barrier.wait();
                        },
                    )
                    .unwrap();
            });
        }
    });
}
