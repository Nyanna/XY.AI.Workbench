#[cfg(test)]
use crate::r::impl_gpu_subengine_request_model::tests::job_cuda::JobCuda;
use crate::h::lane_resource::GpuLaneResource;
#[cfg(test)]
use crate::r::impl_gpu_subengine_request_model::tests::meta_cuda::MetaCuda;
#[cfg(test)]
use crate::r::impl_gpu_subengine_request_model::tests::once_loader_cuda::OnceLoaderCuda;
#[cfg(test)]
use crate::r::impl_gpu_subengine_request_model::tests::res_cuda::ResCuda;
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
