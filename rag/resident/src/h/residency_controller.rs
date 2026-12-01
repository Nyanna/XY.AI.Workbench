use crate::g::backend_factory::BackendFactory;
use crate::g::index_entry::IndexEntry;
use crate::a::index_id::IndexId;
use std::collections::HashMap;
use std::sync::Arc;
use std::sync::RwLock;

pub(crate) struct ResidencyController {
    pub(crate) factory: Arc<dyn BackendFactory>,
    pub(crate) registry: RwLock<HashMap<IndexId, Arc<IndexEntry>>>,
}

#[cfg(test)]
#[path = "test/residency_controller.rs"]
mod tests;
