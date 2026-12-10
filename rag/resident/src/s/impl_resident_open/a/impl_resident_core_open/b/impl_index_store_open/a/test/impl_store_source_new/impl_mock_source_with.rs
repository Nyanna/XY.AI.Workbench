#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_store_source_new::tests::mock_source::MockSource;
use crate::d::snapshot::Snapshot;
use std::default::Default;
use std::option::Option;
use std::sync::Arc;
use std::sync::Mutex;

impl MockSource {
    pub(crate) fn with(snapshot: Option<Snapshot>) -> Arc<MockSource> {
        Arc::new(MockSource {
            current: Mutex::new(snapshot),
            ..MockSource::default()
        })
    }
}
