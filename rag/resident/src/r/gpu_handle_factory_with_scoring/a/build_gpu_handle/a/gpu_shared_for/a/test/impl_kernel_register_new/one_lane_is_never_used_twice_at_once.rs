use crate::e::lane::Lane;
use crate::r::gpu_handle_factory_with_scoring::a::build_gpu_handle::a::gpu_shared_for::a::impl_kernel_register_new::tests::rig_subengine::RigSubengine;
use crate::f::subengine::Subengine;
use crate::i::subengine_core::SubengineCore;
use crate::b::subengine_error::SubengineError;
use crate::r::gpu_handle_factory_with_scoring::a::build_gpu_handle::a::gpu_shared_for::a::impl_kernel_register_new::tests::gpu_rig_fn::gpu_rig;
use crate::a::lane_kind::LaneKind::Query;
use std::sync::atomic::AtomicUsize;
use std::sync::atomic::Ordering::SeqCst;
use std::thread::scope;
use std::thread::sleep;
use std::time::Duration;

#[test]
fn one_lane_is_never_used_twice_at_once() {
    let r = gpu_rig();
    r.core.activate().unwrap();
    let current = AtomicUsize::new(0);
    let peak = AtomicUsize::new(0);
    scope(|s| {
        for _ in 0..4 {
            s.spawn(|| {
                r.core
                    .with_lane(
                        Query,
                        |_| {
                            let now = current.fetch_add(1, SeqCst) + 1;
                            peak.fetch_max(now, SeqCst);
                            sleep(Duration::from_millis(10));
                            current.fetch_sub(1, SeqCst);
                        },
                    )
                    .unwrap();
            });
        }
    });
    assert_eq!(peak.load(SeqCst), 1);
}
