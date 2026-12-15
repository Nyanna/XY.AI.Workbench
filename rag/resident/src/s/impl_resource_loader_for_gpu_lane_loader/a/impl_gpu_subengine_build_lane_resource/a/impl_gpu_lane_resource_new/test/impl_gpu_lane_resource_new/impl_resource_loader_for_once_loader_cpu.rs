use crate::h::cpu_lane_resource::CpuLaneResource;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::impl_gpu_subengine_build_lane_resource::a::impl_gpu_lane_resource_new::impl_gpu_lane_resource_new::tests::once_loader_cpu::OnceLoaderCpu;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::impl_gpu_subengine_build_lane_resource::a::impl_gpu_lane_resource_new::impl_gpu_lane_resource_new::tests::res_cpu::ResCpu;
use crate::a::resource_loader::ResourceLoader;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::impl_gpu_subengine_build_lane_resource::a::impl_gpu_lane_resource_new::impl_gpu_lane_resource_new::tests::test_meta_lane::TestMetaLane;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::impl_gpu_subengine_build_lane_resource::a::impl_gpu_lane_resource_new::impl_gpu_lane_resource_new::tests::test_payload::TestPayload;
use crate::a::lock::lock;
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
