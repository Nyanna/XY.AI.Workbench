use crate::b::allocator_error::AllocatorError;
use crate::a::budget_error::BudgetError;
use crate::a::detect_error::DetectError;
use crate::f::gpu_error::GpuError;
use crate::e::gpu_manager_error::GpuManagerError;
use crate::a::index_id::IndexId;
use crate::a::index_op_error::IndexOpError;
use crate::a::lane_set_error::LaneSetError;
use crate::b::lifecycle_error::LifecycleError;
use crate::a::model_id::ModelId;
use crate::b::subengine_error::SubengineError;
use crate::c::table_swap_error::TableSwapError;
use crate::c::weight_error::WeightError;
use std::fmt;

impl fmt::Display for GpuError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            GpuError::InvalidConfig(m) => write!(f, "ungültige GPU-Konfiguration: {m}"),
            GpuError::NoDevice => write!(f, "keine nutzbare GPU"),
            GpuError::Backend(m) => write!(f, "GPU-Backend: {m}"),
            GpuError::Capability(e) => write!(f, "Capability-Erkennung: {e}"),
            GpuError::Subengine(e) => write!(f, "{e}"),
            GpuError::Memory(e) => write!(f, "VRAM-Speicher: {e}"),
            GpuError::Budget(e) => write!(f, "VRAM-Budget: {e}"),
            GpuError::Lifecycle(e) => write!(f, "Ressourcen-Lebenszyklus: {e:?}"),
            GpuError::IndexMemory(e) => write!(f, "{e}"),
            GpuError::IndexOp(e) => write!(f, "{e}"),
            GpuError::Table(e) => write!(f, "{e}"),
            GpuError::Weights(e) => write!(f, "{e}"),
            GpuError::LaneSet(e) => write!(f, "{e}"),
            GpuError::UnknownModel(m) => write!(f, "Modell {m:?} nicht registriert"),
            GpuError::UnknownIndex(i) => write!(f, "Index {i:?} nicht angebunden"),
            GpuError::AlreadyAttached(i) => write!(f, "Index {i:?} bereits angebunden"),
            GpuError::AlreadyRegistered(m) => {
                write!(f, "Modell {m:?} bereits registriert")
            }
        }
    }
}
