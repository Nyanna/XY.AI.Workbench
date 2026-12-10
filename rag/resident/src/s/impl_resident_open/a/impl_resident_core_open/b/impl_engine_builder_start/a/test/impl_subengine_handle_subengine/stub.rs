#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_subengine_handle_subengine::tests::stub_subengine::StubSubengine;
use std::sync::Arc;
use std::sync::atomic::AtomicUsize;

pub(crate) fn stub(name: &'static str) -> Arc<StubSubengine> {
    Arc::new(StubSubengine {
        name,
        starts: AtomicUsize::new(0),
    })
}
