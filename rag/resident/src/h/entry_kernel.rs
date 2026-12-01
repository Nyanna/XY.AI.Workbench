use crate::g::change::Change;
use crate::b::change_status::ChangeStatus;
use crate::d::event::Event;
use crate::b::event_signal::EventSignal;
use parking_lot::Mutex;
use std::option::Option;
use std::sync::Arc;
use std::sync::atomic::AtomicU8;
use std::sync::atomic::AtomicUsize;

pub(crate) struct EntryKernel {
    pub(crate) phase: AtomicU8,
    pub(crate) change: Mutex<Option<Change>>,
    pub(crate) status: Mutex<ChangeStatus>,
    pub(crate) event: Event,
    pub(crate) signal: EventSignal,
    pub(crate) live: Arc<AtomicUsize>,
}
