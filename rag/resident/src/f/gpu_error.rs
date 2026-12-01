use crate::b::allocator_error::AllocatorError;
use crate::a::budget_error::BudgetError;
use crate::a::detect_error::DetectError;
use crate::e::gpu_manager_error::GpuManagerError;
use crate::a::index_id::IndexId;
use crate::a::index_op_error::IndexOpError;
use crate::a::lane_set_error::LaneSetError;
use crate::b::lifecycle_error::LifecycleError;
use crate::a::model_id::ModelId;
use crate::b::subengine_error::SubengineError;
use crate::c::table_swap_error::TableSwapError;
use crate::c::weight_error::WeightError;
use std::string::String;

#[derive(Debug)]
pub(crate) enum GpuError {
    InvalidConfig(String),
    NoDevice,
    Backend(String),
    Capability(DetectError),
    Subengine(SubengineError),
    Memory(AllocatorError),
    Budget(BudgetError),
    Lifecycle(LifecycleError),
    IndexMemory(GpuManagerError),
    IndexOp(IndexOpError),
    Table(TableSwapError),
    Weights(WeightError),
    LaneSet(LaneSetError),
    UnknownModel(ModelId),
    UnknownIndex(IndexId),
    AlreadyAttached(IndexId),
    AlreadyRegistered(ModelId),
}

#[cfg(test)]
#[path = "test/gpu_error.rs"]
mod tests;
