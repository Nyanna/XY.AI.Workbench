use crate::q::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_table_swap_new::tests::counting_warm_up::CountingWarmUp;
use crate::d::launch_error::LaunchError;
use crate::c::launch_key::LaunchKey;
use crate::a::launch_mode::LaunchMode;
use crate::j::impl_launcher_launch::a::launch_report::LaunchReport;
use crate::h::launcher::Launcher;
use crate::q::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_table_swap_new::tests::recording_lane::RecordingLane;
use crate::q::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_table_swap_new::tests::setup::Setup;
use crate::g::table_swap::TableSwap;
use crate::d::warm_up::WarmUp;
use crate::q::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_table_swap_new::tests::key_of::key_of;
use crate::q::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_table_swap_new::tests::publish::publish;
use crate::q::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_table_swap_new::tests::setup_with::setup_with;
use std::clone::Clone;
use std::convert::AsRef;
use std::default::Default;
use std::iter::IntoIterator;
use std::iter::Iterator;
use std::sync::Arc;
use std::sync::atomic::Ordering;
use std::thread;
use std::vec::Vec;
use crate::a::launch_mode::LaunchMode::Direct;
use std::thread::spawn;

#[test]
fn concurrent_first_launches_have_exactly_one_non_productive() {
    let warm = Arc::new(CountingWarmUp::default());
    let s = setup_with(Arc::clone(&warm) as Arc<dyn WarmUp>);
    publish(&s.swap);
    let launcher = Arc::new(s.launcher);
    let lane = Arc::new(RecordingLane::default());
    let key = key_of("op");
    let threads: Vec<_> = (0..8)
        .map(|_| {
            let launcher = Arc::clone(&launcher);
            let lane = Arc::clone(&lane);
            let key = key.clone();
            spawn(move || {
                launcher
                    .launch(Direct, &key, lane.as_ref(), &vec![0u8])
                    .unwrap()
                    .productive
            })
        })
        .collect();
    let flags: Vec<bool> = threads.into_iter().map(|t| t.join().unwrap()).collect();
    assert_eq!(flags.iter().filter(| p | !** p).count(), 1);
    assert_eq!(warm.calls.load(Ordering::SeqCst), 1);
    assert_eq!(lane.count(), 8);
}
