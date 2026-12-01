#[cfg(test)]
use crate::i::impl_index_manager_run_cycle::tests::fake_index_manager::FakeIndexManager;
use crate::d::index::Index;
use crate::a::stamp::Stamp;
use crate::b::stamp_signal::StampSignal;
use std::sync::Arc;

impl FakeIndexManager {
    pub(crate) fn arc(entries: usize) -> Arc<dyn Index> {
        Arc::new(FakeIndexManager {
            entries,
            signal: StampSignal::new(Stamp(0)),
        })
    }
}
