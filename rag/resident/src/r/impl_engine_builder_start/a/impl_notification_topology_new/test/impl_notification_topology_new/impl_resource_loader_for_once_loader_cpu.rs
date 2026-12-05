use crate::a::lock::lock;
use crate::a::resource_loader::ResourceLoader;
#[cfg(test)]
use crate::r::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::once_loader_cpu::OnceLoaderCpu;
#[cfg(test)]
use crate::r::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::res_cpu::ResCpu;
use std::result::Result;
use std::string::String;
use std::string::ToString;
use std::sync::Arc;

impl ResourceLoader<ResCpu> for OnceLoaderCpu {
    fn load(&self) -> Result<ResCpu, String> {
        let arc = lock(&self.0).take().ok_or("loaded twice")?;
        Arc::try_unwrap(arc).map_err(|_| "resource is shared".to_string())
    }
}
