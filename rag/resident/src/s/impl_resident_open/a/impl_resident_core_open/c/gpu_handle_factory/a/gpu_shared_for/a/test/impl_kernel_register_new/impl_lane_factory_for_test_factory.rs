use crate::a::device_handle::DeviceHandle;
use crate::a::device_kind::DeviceKind;
use crate::e::lane::Lane;
use crate::b::lane_config::LaneConfig;
use crate::f::lane_factory::LaneFactory;
use crate::a::lane_kind::LaneKind;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::mock_stream_subengine::MockStreamSubengine;
use crate::b::stream_backend::StreamBackend;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::test_factory::TestFactory;
use crate::a::lock::lock;
use std::boxed::Box;
use std::clone::Clone;
use std::cmp::PartialEq;
use std::ops::Deref;
use std::option::Option::None;
use std::option::Option::Some;
use std::option::Option;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::string::String;
use std::string::ToString;
use std::sync::Arc;
use std::sync::atomic::Ordering;
use std::thread;
use std::time::Duration;
use crate::a::device_kind::DeviceKind::GpuKind;
use std::sync::atomic::Ordering::SeqCst;
use std::thread::sleep;

impl LaneFactory for TestFactory {
    fn create(&self, cfg: &LaneConfig) -> Result<Lane, String> {
        self.calls.fetch_add(1, SeqCst);
        let delay = self.delay_ms.load(SeqCst);
        if delay > 0 {
            sleep(Duration::from_millis(delay as u64));
        }
        if *lock(&self.fail) == Some(cfg.kind) {
            return Err("boom".to_string());
        }
        let stream: Option<Box<dyn StreamBackend>> = if self
            .stream
            .load(SeqCst) && cfg.device.kind() == GpuKind
        {
            self.live_streams.fetch_add(1, SeqCst);
            Some(
                Box::new(MockStreamSubengine {
                    live: Arc::clone(&self.live_streams),
                }),
            )
        } else {
            None
        };
        self.created.fetch_add(1, SeqCst);
        Ok(Lane::new(cfg.clone(), stream))
    }
}
