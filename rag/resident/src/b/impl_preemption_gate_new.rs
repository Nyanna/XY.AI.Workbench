use crate::a::preemption_gate::PreemptionGate;
use std::default::Default;

impl PreemptionGate {
    pub(crate) fn new() -> PreemptionGate {
        PreemptionGate::default()
    }
}
