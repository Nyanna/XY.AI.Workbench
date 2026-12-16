use crate::h::gpu_lane_resource::GpuLaneResource;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::job_cuda::JobCuda;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::meta_cuda::MetaCuda;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::once_loader_cuda::OnceLoaderCuda;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::res_cuda::ResCuda;
use crate::a::resource_loader::ResourceLoader;
use crate::a::lock::lock;
use std::result::Result;
use std::string::String;
use std::string::ToString;
use std::sync::Arc;

impl ResourceLoader<ResCuda> for OnceLoaderCuda {
    fn load(&self) -> Result<ResCuda, String> {
        let arc = lock(&self.0).take().ok_or("loaded twice")?;
        Arc::try_unwrap(arc).map_err(|_| "resource is shared".to_string())
    }
}
