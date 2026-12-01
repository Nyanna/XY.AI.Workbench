use crate::a::notifier_queue::NotifierQueue;

pub(crate) struct Channels {
    pub(crate) available: NotifierQueue,
    pub(crate) completed: NotifierQueue,
}
