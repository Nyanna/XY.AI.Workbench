use crate::d::event::Event;
use crate::c::pending_slot::PendingSlot;
use crate::a::slot_kernel::SlotKernel;
use std::collections::HashMap;
use std::collections::VecDeque;
use std::time::Duration;
use std::time::Instant;

pub(crate) struct WriterState {
    pub(crate) cursor: u32,
    pub(crate) next_write_no: u64,
    pub(crate) pending: HashMap<u32, PendingSlot>,
    pub(crate) queue: VecDeque<(SlotKernel, Event)>,
    pub(crate) last_sweep: Instant,
    pub(crate) ttl: Duration,
    pub(crate) sweep_interval: Duration,
}
