use crate::a::lane_kind::LaneKind;
#[cfg(test)]
use crate::r::impl_engine_builder_start::a::impl_model_registry_with_builtin::impl_model_registry_with_builtin::tests::test_factory::TestFactory;
use std::option::Option::None;
use std::sync::Arc;
use std::sync::Mutex;
use std::sync::atomic::AtomicBool;
use std::sync::atomic::AtomicUsize;

impl TestFactory {
    pub(crate) fn new(stream: bool) -> Arc<Self> {
        Arc::new(Self {
            calls: AtomicUsize::new(0),
            created: AtomicUsize::new(0),
            live_streams: Arc::new(AtomicUsize::new(0)),
            stream: AtomicBool::new(stream),
            fail: Mutex::new(None),
            delay_ms: AtomicUsize::new(0),
        })
    }
}
