use crate::c::capability_set::CapabilitySet;
use crate::g::engine_view::EngineView;
use crate::a::queue_kind::QueueKind;
use std::collections::HashMap;
use std::vec::Vec;

/// Immutable copy of the planner state; used so that no lock is held while calling out.
pub(crate) struct View {
    pub(crate) started: bool,
    pub(crate) engines: Vec<EngineView>,
    pub(crate) capabilities: CapabilitySet,
    pub(crate) queue_capabilities: HashMap<QueueKind, CapabilitySet>,
}
