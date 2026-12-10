use crate::h::gpu_lane_resource::GpuLaneResource;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::a::impl_gpu_lane_resource_new::impl_gpu_lane_resource_new::tests::once_loader_lane::OnceLoaderLane;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::a::impl_gpu_lane_resource_new::impl_gpu_lane_resource_new::tests::res_lane::ResLane;
use crate::a::resource_loader::ResourceLoader;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::a::impl_gpu_lane_resource_new::impl_gpu_lane_resource_new::tests::test_meta_lane::TestMetaLane;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::a::impl_gpu_lane_resource_new::impl_gpu_lane_resource_new::tests::test_payload::TestPayload;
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
