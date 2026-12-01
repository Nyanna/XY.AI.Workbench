#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_table_swap_new::tests::gated::Gated;
use crate::d::launch_error::LaunchError;
use crate::c::launch_key::LaunchKey;
use crate::a::launch_mode::LaunchMode;
use crate::j::impl_launcher_launch::a::launch_report::LaunchReport;
use crate::h::launcher::Launcher;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_table_swap_new::tests::recording_lane::RecordingLane;
use std::clone::Clone;
use std::convert::AsRef;
use std::result::Result;
use std::sync::Arc;
use std::thread;

pub(crate) fn spawn_launch(
    g: &Gated,
    key: &LaunchKey,
) -> thread::JoinHandle<Result<LaunchReport, LaunchError>> {
    let launcher = Arc::clone(&g.launcher);
    let lane = Arc::clone(&g.lane);
    let key = key.clone();
    thread::spawn(move || {
        launcher.launch(LaunchMode::Direct, &key, lane.as_ref(), &vec![0u8])
    })
}
