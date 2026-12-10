use crate::a::lane_kind::LaneKind;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::test_factory::TestFactory;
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
