use crate::a::preemption_gate::PreemptionGate;

#[derive(Debug)]
pub(crate) struct QueryGuard<'a> {
    pub(crate) gate: &'a PreemptionGate,
}
