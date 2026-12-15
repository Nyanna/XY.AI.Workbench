use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::func_embedding::FuncEmbedding;
use crate::a::kernel_function::KernelFunction;
use std::any::Any;

impl KernelFunction for FuncEmbedding {
    fn as_any(&self) -> &dyn Any {
        self
    }

    fn symbol(&self) -> &str {
        &self.0
    }
}
