#[cfg(test)]
use crate::e::lazy_index::tests::fake_index_manager_test::FakeIndexManagerTest;
use crate::d::index::Index;
use crate::a::stamp::Stamp;
use crate::b::stamp_signal::StampSignal;
use std::sync::Arc;

impl FakeIndexManagerTest {
    pub(crate) fn arc() -> Arc<dyn Index> {
        Arc::new(FakeIndexManagerTest {
            signal: StampSignal::new(Stamp(0)),
        })
    }
}
