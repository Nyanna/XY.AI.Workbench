use crate::h::expansion_control::ExpansionControl;
use crate::f::idle_notice::IdleNotice;
use crate::a::resource_kind::ResourceKind;
use std::iter::Iterator;

impl ExpansionControl {
    pub(crate) fn has_idle(&self) -> bool {
        self.lock().values().any(|set| !set.is_empty())
    }
}
