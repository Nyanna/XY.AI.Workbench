use crate::a::gate_residency::GateResidency;
use crate::f::index_manager::IndexManager;
use crate::b::index_spec::IndexSpec;
use crate::e::residency_backend::ResidencyBackend;
use std::option::Option;
use std::sync::Arc;
use std::sync::Mutex;
use std::sync::RwLock;

pub(crate) struct IndexEntry {
    pub(crate) index: Arc<IndexManager>,
    pub(crate) spec: IndexSpec,
    /// Serializes `ensure`, `reconcile` and `unregister` of one index.
    pub(crate) gate: Mutex<GateResidency>,
    /// Readable without the gate so that `pending` and `run_gap` never wait on `ensure`.
    pub(crate) backend: RwLock<Option<Arc<dyn ResidencyBackend>>>,
}
