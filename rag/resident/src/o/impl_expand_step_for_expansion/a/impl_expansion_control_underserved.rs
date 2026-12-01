use crate::h::expansion_control::ExpansionControl;
use crate::a::resource_kind::ResourceKind;
use std::vec::Vec;

impl ExpansionControl {
    /// Kinds with at least one notification, in ascending kind order.
    pub(crate) fn underserved(&self) -> Vec<ResourceKind> {
        let mut kinds = self.underserved_unsorted();
        kinds.sort();
        kinds
    }
}
