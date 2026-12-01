#[cfg(test)]
use crate::r::impl_gpu_subengine_request_model::tests::res_cuda::ResCuda;
use std::option::Option;
use std::sync::Arc;
use std::sync::Mutex;

pub(crate) struct OnceLoaderCuda(pub(crate) Mutex<Option<Arc<ResCuda>>>);
