use crate::h::expansion_control::ExpansionControl;
use crate::f::idle_notice::IdleNotice;
use crate::g::iteration_outcome::IterationOutcome;
use crate::a::resource_kind::ResourceKind;
use std::clone::Clone;

impl ExpansionControl {
    pub(crate) fn report_iteration(&self, kind: ResourceKind, outcome: &IterationOutcome) {
        let mut state = self.lock();
        if outcome.claimed > 0 {
            state.remove(&kind);
            return;
        }
        if outcome.idle.is_empty() {
            return;
        }
        let set = state.entry(kind).or_default();
        for notice in &outcome.idle {
            set.insert(notice.key.clone(), notice.clone());
        }
    }
}
