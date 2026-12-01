#[cfg(test)]
use crate::r::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::notify::Notify;
#[cfg(test)]
use crate::r::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::notify_mode::NotifyMode;
use std::option::Option;
use std::sync::Arc;
use std::sync::Mutex;

pub(crate) struct NotifyStream {
    pub(crate) mode: NotifyMode,
    pub(crate) stored: Arc<Mutex<Option<Notify>>>,
}
