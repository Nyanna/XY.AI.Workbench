use crate::a::cycle_guard::CycleGuard;
use crate::b::cycle_observer::CycleObserver;
use crate::a::index_id::IndexId;
#[cfg(test)]
use crate::i::impl_index_manager_run_cycle::tests::recording_guard::RecordingGuard;
#[cfg(test)]
use crate::i::impl_index_manager_run_cycle::tests::recording_observer::RecordingObserver;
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
