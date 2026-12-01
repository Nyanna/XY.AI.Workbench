use crate::g::backend_factory::BackendFactory;
use crate::g::index_entry::IndexEntry;
use crate::a::index_id::IndexId;
use crate::h::residency_controller::ResidencyController;
use std::collections::HashMap;
use std::sync::Arc;
use std::sync::RwLock;

impl ResidencyController {
    pub(crate) fn new(factory: Arc<dyn BackendFactory>) -> ResidencyController {
        ResidencyController {
            factory,
            registry: RwLock::new(HashMap::new()),
        }
    }
}
