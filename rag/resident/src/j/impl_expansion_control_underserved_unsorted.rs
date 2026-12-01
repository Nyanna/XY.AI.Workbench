use crate::h::expansion_control::ExpansionControl;
use crate::f::idle_notice::IdleNotice;
use crate::a::resource_kind::ResourceKind;
use std::iter::Iterator;
use std::vec::Vec;

impl ExpansionControl {
    pub(crate) fn underserved_unsorted(&self) -> Vec<ResourceKind> {
        self.lock()
            .iter()
            .filter(|(_, set)| !set.is_empty())
            .map(|(kind, _)| *kind)
            .collect()
    }
}
