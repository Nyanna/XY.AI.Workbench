use crate::e::cell_selector::CellSelector;
use crate::a::entry_id::EntryId;
use crate::a::epoch::Epoch;
use crate::b::gpu_manager_config::GpuManagerConfig;
use crate::k::gpu_services::GpuServices;
use crate::e::index_writer::IndexWriter;
use crate::e::lazy_index::LazyIndex;
use crate::h::loaded_queue::LoadedQueue;
use crate::e::reconciler::Reconciler;
use crate::h::scope_resolver_registry::ScopeResolverRegistry;
use crate::c::segment::Segment;
use crate::a::stamp::Stamp;
use crate::j::state_state::StateState;
use crate::a::vram_table::VramTable;
use std::option::Option;
use std::sync::Arc;
use std::sync::Mutex;
use std::vec::Vec;

pub(crate) struct InnerState {
    pub(crate) services: Arc<dyn GpuServices>,
    pub(crate) index: Arc<dyn LazyIndex>,
    pub(crate) resolver: Arc<ScopeResolverRegistry>,
    pub(crate) cell_selector: Option<Arc<dyn CellSelector>>,
    pub(crate) queue: LoadedQueue,
    pub(crate) cfg: GpuManagerConfig,
    pub(crate) slot_bytes: u64,
    pub(crate) row_bytes: usize,
    /// The records lock; a leaf in the lock order.
    pub(crate) state: Mutex<StateState>,
    /// Serializes slot placement of `ensure` and `reconcile_iteration`.
    pub(crate) place_lock: Mutex<()>,
    /// Segments to hand back to the arena once their table epoch is unreferenced.
    pub(crate) deferred: Mutex<Vec<(Segment, Epoch)>>,
    pub(crate) sync: Mutex<Option<VramTable>>,
    pub(crate) reconciler: Mutex<Option<Reconciler>>,
    pub(crate) writer: Mutex<Option<Arc<IndexWriter>>>,
    /// Writes seen while the residency mutex was busy; resolved in `SlotUpdates::apply`.
    pub(crate) mirror_candidates: Mutex<Vec<(EntryId, Stamp)>>,
}
