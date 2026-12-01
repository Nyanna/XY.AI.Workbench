#[cfg(test)]
use crate::i::impl_index_manager_run_cycle::tests::recording_guard::RecordingGuard;
use std::ops::Drop;

impl Drop for RecordingGuard {
    fn drop(&mut self) {
        self.0.lock().unwrap().push(format!("exit {}", self.1));
    }
}
