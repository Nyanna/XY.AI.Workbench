use crate::a::index_id::IndexId;
use crate::f::index_manager::IndexManager;
use crate::b::index_spec::IndexSpec;
use crate::e::residency_backend::ResidencyBackend;
use std::marker::Send;
use std::marker::Sync;
use std::result::Result;
use std::string::String;
use std::sync::Arc;

pub(crate) trait BackendFactory: Send + Sync {
    fn create(
        &self,
        id: &IndexId,
        spec: &IndexSpec,
        index: Arc<IndexManager>,
    ) -> Result<Arc<dyn ResidencyBackend>, String>;
}
