use crate::a::notifier_worker::NotifierWorker;
use crate::b::work_source::WorkSource;
use std::sync::Arc;
use std::sync::atomic::AtomicBool;

pub(crate) struct SharedWorker {
    pub(crate) notifier: NotifierWorker,
    pub(crate) stop: AtomicBool,
    pub(crate) source: Arc<dyn WorkSource>,
}
