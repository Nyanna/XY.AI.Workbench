#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_table_swap_new::tests::first_call::FirstCall;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_table_swap_new::tests::gated::Gated;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_table_swap_new::tests::gated_warm_up::GatedWarmUp;
use crate::d::launch_error::LaunchError;
use crate::c::launch_key::LaunchKey;
use crate::j::impl_launcher_launch::a::launch_report::LaunchReport;
use crate::h::launcher::Launcher;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_table_swap_new::tests::recording_lane::RecordingLane;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_table_swap_new::tests::settle::SETTLE;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_table_swap_new::tests::gated_fn::gated;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_table_swap_new::tests::key_of::key_of;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_table_swap_new::tests::spawn_launch::spawn_launch;
use std::string::ToString;
use std::sync::atomic::Ordering;
use std::thread;

#[test]
fn failed_warm_up_hands_over_to_waiting_launch() {
    let g = gated(FirstCall::Fail);
    let key = key_of("op");
    let first = spawn_launch(&g, &key);
    g.entered.recv().unwrap();
    let second = spawn_launch(&g, &key);
    thread::sleep(SETTLE);
    assert!(! second.is_finished());
    g.open.send(()).unwrap();
    assert_eq!(
        first.join().unwrap().unwrap_err(), LaunchError::WarmUp("gated boom".to_string())
    );
    assert!(! second.join().unwrap().unwrap().productive);
    assert_eq!(g.warm.calls.load(Ordering::SeqCst), 2);
    assert_eq!(g.lane.count(), 1);
    assert!(g.launcher.is_warm(& key));
}
