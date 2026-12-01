use crate::d::launch_error::LaunchError;
use crate::c::launch_key::LaunchKey;
use crate::a::launch_mode::LaunchMode;
use crate::j::impl_launcher_launch::a::launch_report::LaunchReport;
use crate::h::launcher::Launcher;
use crate::e::impl_warm_up_for_no_warm_up::a::no_warm_up::NoWarmUp;
use crate::a::reader_id::ReaderId;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_table_swap_new::tests::recording_lane::RecordingLane;
use crate::g::table_swap::TableSwap;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_table_swap_new::tests::key_of::key_of;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_table_swap_new::tests::make_swap::make_swap;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_table_swap_new::tests::publish::publish;
use std::default::Default;
use std::result::Result::Err;
use std::sync::Arc;

#[test]
fn rejection_does_not_touch_unknown_reader() {
    let swap = make_swap();
    publish(&swap);
    let launcher = Launcher::new(swap, ReaderId(999), Arc::new(NoWarmUp));
    let lane = RecordingLane::default();
    let result = launcher.launch(LaunchMode::Persistent, &key_of("op"), &lane, &vec![]);
    assert!(matches!(result, Err(LaunchError::NotAvailable { .. })));
}
