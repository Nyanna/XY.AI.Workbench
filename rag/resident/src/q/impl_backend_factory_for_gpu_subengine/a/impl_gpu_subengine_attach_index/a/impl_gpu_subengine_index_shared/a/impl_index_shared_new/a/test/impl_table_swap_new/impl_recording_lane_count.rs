use crate::b::launch_args::LaunchArgs;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_table_swap_new::tests::recording_lane::RecordingLane;
use crate::a::lock::lock;

impl RecordingLane {
    pub(crate) fn count(&self) -> usize {
        lock(&self.calls).len()
    }
}
