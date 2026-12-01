use crate::c::capability_set::CapabilitySet;
use crate::d::engine_state::EngineState;
use crate::a::queue_kind::QueueKind;
use std::collections::HashMap;
use std::default::Default;
use std::vec::Vec;

#[derive(Default)]
pub(crate) struct StatePlanner {
    pub(crate) started: bool,
    pub(crate) engines: Vec<EngineState>,
    pub(crate) capabilities: CapabilitySet,
    pub(crate) queue_capabilities: HashMap<QueueKind, CapabilitySet>,
}
