use crate::h::lane_resource::GpuLaneResource;
#[cfg(test)]
use crate::r::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::once_loader_lane::OnceLoaderLane;
#[cfg(test)]
use crate::r::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::res_lane::ResLane;
use crate::a::resource_loader::ResourceLoader;
#[cfg(test)]
use crate::r::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::test_meta_lane::TestMetaLane;
#[cfg(test)]
use crate::r::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::test_payload::TestPayload;
use std::result::Result;
use std::string::String;
use std::string::ToString;
use std::sync::Arc;

impl ResourceLoader<ResLane> for OnceLoaderLane {
    fn load(&self) -> Result<ResLane, String> {
        let arc = self.0.lock().unwrap().take().ok_or("loaded twice")?;
        Arc::try_unwrap(arc).map_err(|_| "resource is shared".to_string())
    }
}
