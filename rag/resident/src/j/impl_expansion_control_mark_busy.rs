use crate::h::expansion_control::ExpansionControl;
use crate::f::idle_notice::IdleNotice;
use crate::a::resource_kind::ResourceKind;
use std::option::Option::Some;

impl ExpansionControl {
    pub(crate) fn mark_busy(&self, kind: ResourceKind, key: &str) {
        let mut state = self.lock();
        if let Some(set) = state.get_mut(&kind) {
            set.remove(key);
            if set.is_empty() {
                state.remove(&kind);
            }
        }
    }
}
