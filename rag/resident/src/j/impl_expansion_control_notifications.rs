use crate::h::expansion_control::ExpansionControl;
use crate::f::idle_notice::IdleNotice;
use crate::a::resource_kind::ResourceKind;
use std::iter::Iterator;
use std::vec::Vec;

impl ExpansionControl {
    pub(crate) fn notifications(&self, kind: ResourceKind) -> Vec<IdleNotice> {
        self.lock()
            .get(&kind)
            .map(|set| set.values().cloned().collect())
            .unwrap_or_default()
    }
}
