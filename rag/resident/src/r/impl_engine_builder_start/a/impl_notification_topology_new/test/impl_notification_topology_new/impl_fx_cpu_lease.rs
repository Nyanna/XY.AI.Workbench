use crate::d::lease_resource::LeaseResource;
use crate::e::init_request::InitRequest;
#[cfg(test)]
use crate::r::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::fx_cpu::FxCpu;
#[cfg(test)]
use crate::r::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::res_cpu::ResCpu;
use std::time::Instant;

impl FxCpu {
    pub(crate) fn lease(&self) -> LeaseResource<ResCpu> {
        match self.registry.request_init("lanes", 1, Instant::now()) {
            InitRequest::Ready(lease) => lease,
            _ => panic!("resource not ready"),
        }
    }
}
