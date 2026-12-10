use crate::a::device_handle::DeviceHandle;
use crate::a::device_kind::DeviceKind;
use crate::e::lane::Lane;
use crate::b::lane_config::LaneConfig;
use crate::f::lane_factory::LaneFactory;
use crate::a::lane_kind::LaneKind;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::mock_stream_subengine::MockStreamSubengine;
use crate::b::stream_backend::StreamBackend;
#[cfg(test)]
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

impl LaneFactory for TestFactory {
    fn create(&self, cfg: &LaneConfig) -> Result<Lane, String> {
        self.calls.fetch_add(1, Ordering::SeqCst);
        let delay = self.delay_ms.load(Ordering::SeqCst);
        if delay > 0 {
            thread::sleep(Duration::from_millis(delay as u64));
        }
        if *lock(&self.fail) == Some(cfg.kind) {
            return Err("boom".to_string());
        }
        let stream: Option<Box<dyn StreamBackend>> = if self
            .stream
            .load(Ordering::SeqCst) && cfg.device.kind() == DeviceKind::Gpu
        {
            self.live_streams.fetch_add(1, Ordering::SeqCst);
            Some(
                Box::new(MockStreamSubengine {
                    live: Arc::clone(&self.live_streams),
                }),
            )
        } else {
            None
        };
        self.created.fetch_add(1, Ordering::SeqCst);
        Ok(Lane::new(cfg.clone(), stream))
    }
}
