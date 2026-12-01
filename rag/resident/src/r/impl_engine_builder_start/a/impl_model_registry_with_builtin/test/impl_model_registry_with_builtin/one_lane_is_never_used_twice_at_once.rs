use crate::e::lane::Lane;
use crate::a::lane_kind::LaneKind;
#[cfg(test)]
use crate::r::impl_engine_builder_start::a::impl_model_registry_with_builtin::impl_model_registry_with_builtin::tests::rig_subengine::RigSubengine;
use crate::f::subengine::Subengine;
use crate::i::subengine_core::SubengineCore;
use crate::b::subengine_error::SubengineError;
#[cfg(test)]
use crate::r::impl_engine_builder_start::a::impl_model_registry_with_builtin::impl_model_registry_with_builtin::tests::gpu_rig_fn::gpu_rig;
use std::sync::atomic::AtomicUsize;
use std::sync::atomic::Ordering;
use std::thread;
use std::time::Duration;

#[test]
fn one_lane_is_never_used_twice_at_once() {
    let r = gpu_rig();
    r.core.activate().unwrap();
    let current = AtomicUsize::new(0);
    let peak = AtomicUsize::new(0);
    thread::scope(|s| {
        for _ in 0..4 {
            s.spawn(|| {
                r.core
                    .with_lane(
                        LaneKind::Query,
                        |_| {
                            let now = current.fetch_add(1, Ordering::SeqCst) + 1;
                            peak.fetch_max(now, Ordering::SeqCst);
                            thread::sleep(Duration::from_millis(10));
                            current.fetch_sub(1, Ordering::SeqCst);
                        },
                    )
                    .unwrap();
            });
        }
    });
    assert_eq!(peak.load(Ordering::SeqCst), 1);
}
