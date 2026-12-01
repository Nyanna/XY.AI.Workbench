use crate::b::change_event::ChangeEvent;
use crossbeam::channel::Sender;
use std::sync::Arc;
use std::sync::atomic::AtomicU64;

pub(crate) struct SubscriberSlot {
    pub(crate) tx: Sender<ChangeEvent>,
    pub(crate) dropped: Arc<AtomicU64>,
}
