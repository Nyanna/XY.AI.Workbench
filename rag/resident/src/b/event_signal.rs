use crate::a::cpu_state::CpuState;
use std::clone::Clone;
use std::sync::Arc;

#[derive(Clone, Debug)]
pub(crate) struct EventSignal {
    pub(crate) state: Arc<CpuState>,
}
