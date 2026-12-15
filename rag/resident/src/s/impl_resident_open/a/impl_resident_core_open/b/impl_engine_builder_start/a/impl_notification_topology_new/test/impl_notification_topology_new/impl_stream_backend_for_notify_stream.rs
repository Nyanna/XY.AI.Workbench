use crate::a::gpu_event_backend::GpuEventBackend;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::notify::Notify;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::notify_mode::NotifyMode;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::notify_stream::NotifyStream;
use crate::b::stream_backend::StreamBackend;
use std::boxed::Box;
use std::ops::DerefMut;
use std::ops::FnOnce;
use std::option::Option::Some;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::string::String;
use std::string::ToString;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::notify_mode::NotifyMode::Fail;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::notify_mode::NotifyMode::Immediate;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::notify_mode::NotifyMode::Store;

impl StreamBackend for NotifyStream {
    fn notify_on_complete(&self, f: Notify) -> Result<bool, String> {
        match self.mode {
            Store => {
                *self.stored.lock().unwrap() = Some(f);
                Ok(true)
            }
            Immediate => {
                f();
                Ok(true)
            }
            Fail => Err("host function rejected".to_string()),
        }
    }

    fn record_event(&self) -> Result<Box<dyn GpuEventBackend>, String> {
        Err("unused".to_string())
    }
}
