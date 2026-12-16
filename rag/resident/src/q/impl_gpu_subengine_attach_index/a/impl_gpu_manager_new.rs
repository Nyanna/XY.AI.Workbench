use crate::e::gpu_manager_error::GpuManagerError::InvalidConfig;
use crate::e::cell_selector::CellSelector;
use crate::a::d_type_d::DTypeD;
use crate::a::entry_id::EntryId;
use crate::m::gpu_manager::GpuManager;
use crate::b::gpu_manager_config::GpuManagerConfig;
use crate::e::gpu_manager_error::GpuManagerError;
use crate::k::gpu_services::GpuServices;
use crate::e::index_writer::IndexWriter;
use crate::l::inner_state::InnerState;
use crate::e::lazy_index::LazyIndex;
use crate::h::loaded_queue::LoadedQueue;
use crate::e::reconciler::Reconciler;
use crate::h::scope_resolver_registry::ScopeResolverRegistry;
use crate::c::segment::Segment;
use crate::a::slot_class::SlotClass;
use crate::c::slot_error::SlotError;
use crate::a::stamp::Stamp;
use crate::j::state_state::StateState;
use crate::a::vram_table::VramTable;
use crate::d::slot_size::slot_size;
use std::convert::From;
use std::convert::Into;
use std::default::Default;
use std::ops::Fn;
use std::option::Option::None;
use std::option::Option;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::string::String;
use std::string::ToString;
use std::sync::Arc;
use std::sync::Mutex;
use std::vec::Vec;

impl GpuManager {
    /// Validates only. Loads nothing, allocates nothing and does not call `LazyIndex::get`.
    pub(crate) fn new(
        services: Arc<dyn GpuServices>,
        index: Arc<dyn LazyIndex>,
        resolver: Arc<ScopeResolverRegistry>,
        cell_selector: Option<Arc<dyn CellSelector>>,
        queue: LoadedQueue,
        cfg: GpuManagerConfig,
    ) -> Result<GpuManager, GpuManagerError> {
        let invalid = |text: String| InvalidConfig(text);
        if cfg.dim == 0 {
            return Err(invalid("dimension must be non-zero".into()));
        }
        if !matches!(cfg.dtype, DTypeD::F32 | DTypeD::F16 | DTypeD::BF16) {
            return Err(invalid(format!("unsupported dtype {:?}", cfg.dtype)));
        }
        let slot_bytes = u64::from(
            slot_size(cfg.class, cfg.dim, cfg.dtype).map_err(|e| invalid(e.to_string()))?,
        );
        if cfg.segment_bytes < slot_bytes {
            return Err(
                invalid(
                    format!(
                        "segment of {} bytes is shorter than a slot of {slot_bytes} bytes",
                        cfg.segment_bytes
                    ),
                ),
            );
        }
        let row_bytes = cfg.dim as usize * cfg.dtype.size_in_bytes();
        Ok(GpuManager {
            inner: Arc::new(InnerState {
                services,
                index,
                resolver,
                cell_selector,
                queue,
                cfg,
                slot_bytes,
                row_bytes,
                state: Mutex::new(StateState::default()),
                place_lock: Mutex::new(()),
                deferred: Mutex::new(Vec::new()),
                sync: Mutex::new(None),
                reconciler: Mutex::new(None),
                writer: Mutex::new(None),
                mirror_candidates: Mutex::new(Vec::new()),
            }),
        })
    }
}
