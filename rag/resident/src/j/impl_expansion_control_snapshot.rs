use crate::h::expansion_control::ExpansionControl;
use crate::f::idle_notice::IdleNotice;
use crate::a::resource_kind::ResourceKind;
use std::iter::Iterator;
use std::vec::Vec;

impl ExpansionControl {
    pub(crate) fn snapshot(&self) -> Vec<IdleNotice> {
        self.lock().values().flat_map(|set| set.values().cloned()).collect()
    }
}
