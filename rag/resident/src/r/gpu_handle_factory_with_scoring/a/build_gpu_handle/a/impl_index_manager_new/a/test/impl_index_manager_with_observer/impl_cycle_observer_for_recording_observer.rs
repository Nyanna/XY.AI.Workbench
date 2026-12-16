use crate::a::cycle_guard::CycleGuard;
use crate::b::cycle_observer::CycleObserver;
use crate::a::index_id::IndexId;
use crate::r::gpu_handle_factory_with_scoring::a::build_gpu_handle::a::impl_index_manager_new::a::impl_index_manager_with_observer::tests::recording_guard::RecordingGuard;
use crate::r::gpu_handle_factory_with_scoring::a::build_gpu_handle::a::impl_index_manager_new::a::impl_index_manager_with_observer::tests::recording_observer::RecordingObserver;
use std::boxed::Box;
use std::clone::Clone;
use std::sync::Arc;

impl CycleObserver for RecordingObserver {
    fn enter(&self, index_id: &IndexId, cycle: &str) -> Box<dyn CycleGuard> {
        let label = format!("{index_id} {cycle}");
        self.0.lock().unwrap().push(format!("enter {label}"));
        Box::new(RecordingGuard(Arc::clone(&self.0), label))
    }
}
