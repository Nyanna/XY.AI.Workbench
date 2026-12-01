#[cfg(test)]
use crate::i::impl_entry_store_upsert::tests::mock_source::MockSource;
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
