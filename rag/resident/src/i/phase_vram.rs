use crate::h::reserved_vram::ReservedVram;
use std::sync::Arc;

pub(crate) enum PhaseVram {
    Idle,
    Reserving,
    Ready(Arc<ReservedVram>),
}
