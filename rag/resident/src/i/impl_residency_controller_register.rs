use crate::a::d_type_d::DTypeD;
use crate::a::gate_residency::GateResidency;
use crate::g::index_entry::IndexEntry;
use crate::a::index_id::IndexId;
use crate::f::index_manager::IndexManager;
use crate::b::index_spec::IndexSpec;
use crate::h::residency_controller::ResidencyController;
use crate::b::residency_error_residency::ResidencyErrorResidency;
use crate::a::slot_class::SlotClass;
use crate::c::slot_error::SlotError;
use crate::d::slot_size::slot_size;
use crate::b::residency_error_residency::ResidencyErrorResidency::AlreadyRegistered;
use crate::b::residency_error_residency::ResidencyErrorResidency::InvalidSpec;
use std::convert::From;
use std::option::Option::None;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::sync::Arc;
use std::sync::Mutex;
use std::sync::PoisonError;
use std::sync::RwLock;

impl ResidencyController {
    pub(crate) fn register(
        &self,
        id: IndexId,
        index: Arc<IndexManager>,
        spec: IndexSpec,
    ) -> Result<(), ResidencyErrorResidency> {
        let needed = slot_size(spec.class, spec.dim, spec.dtype)
            .map_err(|_| InvalidSpec)?;
        if spec.dim == 0 || spec.segment_bytes < u64::from(needed) {
            return Err(InvalidSpec);
        }
        let mut registry = self.registry.write().unwrap_or_else(PoisonError::into_inner);
        if registry.contains_key(&id) {
            return Err(AlreadyRegistered(id));
        }
        registry
            .insert(
                id,
                Arc::new(IndexEntry {
                    index,
                    spec,
                    gate: Mutex::new(GateResidency { closed: false }),
                    backend: RwLock::new(None),
                }),
            );
        Ok(())
    }
}
