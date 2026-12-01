use crate::d::launch_error::LaunchError;
use crate::c::launch_key::LaunchKey;
use crate::a::launch_mode::LaunchMode;
use crate::j::impl_launcher_launch::a::launch_report::LaunchReport;
use crate::h::launcher::Launcher;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_table_swap_new::tests::recording_lane::RecordingLane;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_table_swap_new::tests::setup::Setup;
use crate::g::table_swap::TableSwap;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_table_swap_new::tests::key_of::key_of;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_table_swap_new::tests::publish::publish;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_table_swap_new::tests::setup_launch::setupLaunch;
use std::clone::Clone;
use std::convert::AsRef;
use std::default::Default;
use std::iter::Iterator;
use std::sync::Arc;
use std::thread;
use std::vec::Vec;

#[test]
fn parallel_launches_over_different_keys() {
    let s = setupLaunch();
    publish(&s.swap);
    let launcher = Arc::new(s.launcher);
    let lane = Arc::new(RecordingLane::default());
    let threads: Vec<_> = (0..8)
        .map(|i| {
            let launcher = Arc::clone(&launcher);
            let lane = Arc::clone(&lane);
            thread::spawn(move || {
                let key = key_of(&format!("op{i}"));
                let first = launcher
                    .launch(LaunchMode::Direct, &key, lane.as_ref(), &vec![])
                    .unwrap();
                let second = launcher
                    .launch(LaunchMode::Direct, &key, lane.as_ref(), &vec![])
                    .unwrap();
                (first.productive, second.productive)
            })
        })
        .collect();
    for t in threads {
        assert_eq!(t.join().unwrap(), (false, true));
    }
    assert_eq!(lane.count(), 16);
}
