#[cfg(test)]
use crate::r::impl_gpu_subengine_request_model::tests::job_cuda::JobCuda;
use crate::h::lane_resource::GpuLaneResource;
#[cfg(test)]
use crate::r::impl_gpu_subengine_request_model::tests::meta_cuda::MetaCuda;

pub(crate) type ResCuda = GpuLaneResource<MetaCuda, JobCuda>;
