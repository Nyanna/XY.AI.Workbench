use crate::f::score_range::a::task_class::TaskClass::Indexing;
use crate::f::score_range::a::task_class::TaskClass::Query;
use crate::a::preemption_gate::PreemptionGate;
use crate::f::score_range::a::task_class::TaskClass;

impl PreemptionGate {
    pub(crate) fn should_preempt(&self, class: TaskClass) -> bool {
        match class {
            Query => false,
            Indexing => self.waiting_queries() > 0,
        }
    }
}

#[cfg(test)]
#[path = "test/impl_preemption_gate_should_preempt.rs"]
mod tests;
