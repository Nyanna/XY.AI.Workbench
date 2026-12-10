#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::impl_index_manager_new::a::impl_index_manager_with_observer::tests::fake_index_manager::FakeIndexManager;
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
