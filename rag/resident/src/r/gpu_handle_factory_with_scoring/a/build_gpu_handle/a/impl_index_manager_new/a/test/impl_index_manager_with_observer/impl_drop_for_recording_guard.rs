use crate::r::gpu_handle_factory_with_scoring::a::build_gpu_handle::a::impl_index_manager_new::a::impl_index_manager_with_observer::tests::recording_guard::RecordingGuard;
use std::ops::Drop;

impl Drop for RecordingGuard {
    fn drop(&mut self) {
        self.0.lock().unwrap().push(format!("exit {}", self.1));
    }
}
