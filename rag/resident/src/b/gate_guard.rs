use crate::a::gate_measurement::GateMeasurement;

pub(crate) struct GateGuard<'a> {
    pub(crate) gate: &'a GateMeasurement,
}
