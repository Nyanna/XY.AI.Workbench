#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::notify::Notify;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::notify_mode::NotifyMode;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::notify_stream::NotifyStream;
use std::clone::Clone;
use std::option::Option::None;
use std::option::Option;
use std::sync::Arc;
use std::sync::Mutex;

pub(crate) fn notify_stream(mode: NotifyMode) -> (NotifyStream, Arc<Mutex<Option<Notify>>>) {
    let stored = Arc::new(Mutex::new(None));
    (
        NotifyStream {
            mode,
            stored: Arc::clone(&stored),
        },
        stored,
    )
}
