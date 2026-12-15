use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::mock_index_cpu::MockIndexCpu;
use crate::a::stamp::Stamp;
use crate::b::stamp_signal::StampSignal;
use std::iter::IntoIterator;
use std::iter::Iterator;
use std::sync::Arc;
use std::vec::Vec;

impl MockIndexCpu {
    pub(crate) fn new(rows: Vec<(u64, Vec<u8>)>) -> Arc<Self> {
        Arc::new(Self {
            rows: rows.into_iter().collect(),
            signal: StampSignal::new(Stamp(0)),
        })
    }
}
