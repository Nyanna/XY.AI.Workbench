use crate::b::change_event::ChangeEvent;
use crossbeam::channel::Receiver;
use std::sync::Arc;
use std::sync::atomic::AtomicU64;

pub(crate) struct Subscriber {
    pub(crate) rx: Receiver<ChangeEvent>,
    pub(crate) dropped: Arc<AtomicU64>,
}
