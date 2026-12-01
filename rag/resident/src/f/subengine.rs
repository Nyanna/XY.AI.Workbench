use crate::c::capability_set::CapabilitySet;
use crate::a::model_id::ModelId;
use crate::a::queue_kind::QueueKind;
use crate::a::resource_kind::ResourceKind;
use crate::e::resource_requirements::ResourceRequirements;
use std::marker::Send;
use std::marker::Sync;
use std::option::Option;
use std::result::Result;
use std::string::String;
use std::vec::Vec;

/// Contract with a sub-engine. All methods are callable from any thread.
pub(crate) trait Subengine: Send + Sync {
    /// Unique within one planner.
    fn name(&self) -> String;
    /// Starts the sub-engine (e.g. spawns workers). Idempotent.
    fn start(&self) -> Result<(), String>;
    /// Capability sets per queue. Called after a successful start.
    fn capabilities(&self) -> Vec<(QueueKind, CapabilitySet)>;
    /// Initial resource kinds offered.
    fn offers(&self) -> Vec<ResourceKind>;
    /// Tells which resources an operation needs. Non-blocking.
    fn announce(&self, req: &ResourceRequirements);
    /// Blocks until the sub-engine is ready for operations. Idempotent.
    fn activate(&self) -> Result<(), String>;
    /// Loaded means initialized and in memory.
    fn is_loaded(&self, kind: ResourceKind, model: Option<&ModelId>) -> bool;
}
