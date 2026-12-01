use crate::g::backend_factory::BackendFactory;
use crate::f::gpu_error::GpuError;
use crate::p::gpu_subengine::GpuSubengine;
use crate::a::index_id::IndexId;
use crate::f::index_manager::IndexManager;
use crate::o::index_memory::IndexMemory;
use crate::n::index_operations::IndexOperations;
use crate::b::index_spec::IndexSpec;
use crate::e::residency_backend::ResidencyBackend;
use std::clone::Clone;
use std::result::Result::Ok;
use std::result::Result;
use std::string::String;
use std::string::ToString;
use std::sync::Arc;

impl BackendFactory for GpuSubengine {
    fn create(
        &self,
        id: &IndexId,
        spec: &IndexSpec,
        index: Arc<IndexManager>,
    ) -> Result<Arc<dyn ResidencyBackend>, String> {
        let memory = self
            .attach_index(id.clone(), index, *spec)
            .map_err(|e| e.to_string())?;
        Ok(Arc::clone(&memory.ops) as Arc<dyn ResidencyBackend>)
    }
}
