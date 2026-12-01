#[cfg(test)]
use crate::r::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::run_log::RunLog;
#[cfg(test)]
use crate::r::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::test_runner::TestRunner;
use std::iter::IntoIterator;
use std::iter::Iterator;
use std::vec::Vec;

impl TestRunner {
    pub(crate) fn run_ids(&self) -> Vec<Vec<u32>> {
        self.runs().into_iter().map(|r| r.ids).collect()
    }
}
