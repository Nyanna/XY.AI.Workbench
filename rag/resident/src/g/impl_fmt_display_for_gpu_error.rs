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
use crate::f::gpu_error::GpuError::AlreadyAttached;
use crate::f::gpu_error::GpuError::AlreadyRegistered;
use crate::f::gpu_error::GpuError::Backend;
use crate::f::gpu_error::GpuError::Budget;
use crate::f::gpu_error::GpuError::Capability;
use crate::f::gpu_error::GpuError::IndexMemory;
use crate::f::gpu_error::GpuError::IndexOp;
use crate::f::gpu_error::GpuError::InvalidConfig;
use crate::f::gpu_error::GpuError::LaneSet;
use crate::f::gpu_error::GpuError::Lifecycle;
use crate::f::gpu_error::GpuError::Memory;
use crate::f::gpu_error::GpuError::NoDevice;
use crate::f::gpu_error::GpuError::Subengine;
use crate::f::gpu_error::GpuError::Table;
use crate::f::gpu_error::GpuError::UnknownIndex;
use crate::f::gpu_error::GpuError::UnknownModel;
use crate::f::gpu_error::GpuError::Weights;
use std::fmt::Display;
use std::fmt::Formatter;
use std::fmt::Result;

impl Display for GpuError {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        match self {
            InvalidConfig(m) => write!(f, "ungültige GPU-Konfiguration: {m}"),
            NoDevice => write!(f, "keine nutzbare GPU"),
            Backend(m) => write!(f, "GPU-Backend: {m}"),
            Capability(e) => write!(f, "Capability-Erkennung: {e}"),
            Subengine(e) => write!(f, "{e}"),
            Memory(e) => write!(f, "VRAM-Speicher: {e}"),
            Budget(e) => write!(f, "VRAM-Budget: {e}"),
            Lifecycle(e) => write!(f, "Ressourcen-Lebenszyklus: {e:?}"),
            IndexMemory(e) => write!(f, "{e}"),
            IndexOp(e) => write!(f, "{e}"),
            Table(e) => write!(f, "{e}"),
            Weights(e) => write!(f, "{e}"),
            LaneSet(e) => write!(f, "{e}"),
            UnknownModel(m) => write!(f, "Modell {m:?} nicht registriert"),
            UnknownIndex(i) => write!(f, "Index {i:?} nicht angebunden"),
            AlreadyAttached(i) => write!(f, "Index {i:?} bereits angebunden"),
            AlreadyRegistered(m) => {
                write!(f, "Modell {m:?} bereits registriert")
            }
        }
    }
}
