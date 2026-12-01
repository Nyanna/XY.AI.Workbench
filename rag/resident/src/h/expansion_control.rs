use crate::f::idle_notice::IdleNotice;
use crate::g::notice_sets::NoticeSets;
use crate::a::resource_kind::ResourceKind;
use std::default::Default;
use std::sync::Mutex;

/// Idle-notification sets per sub-engine kind plus expansion decisions.
#[derive(Debug, Default)]
pub(crate) struct ExpansionControl {
    pub(crate) state: Mutex<NoticeSets>,
}

#[cfg(test)]
#[path = "test/expansion_control.rs"]
mod tests;
