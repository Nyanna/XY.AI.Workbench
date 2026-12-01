#[cfg(test)]
use crate::r::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::run_log::RunLog;
#[cfg(test)]
use crate::r::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::test_runner::TestRunner;
use std::clone::Clone;
use std::vec::Vec;

impl TestRunner {
    pub(crate) fn runs(&self) -> Vec<RunLog> {
        self.runs.lock().unwrap().clone()
    }
}
