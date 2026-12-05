#[cfg(test)]
use crate::r::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::res_cpu::ResCpu;
use std::option::Option;
use std::sync::Arc;
use std::sync::Mutex;

pub(crate) struct OnceLoaderCpu(pub(crate) Mutex<Option<Arc<ResCpu>>>);
