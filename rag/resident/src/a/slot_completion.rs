use std::default::Default;
use std::option::Option;
use std::task::Waker;

#[derive(Debug, Default)]
pub(crate) struct SlotCompletion {
    pub(crate) notified: bool,
    pub(crate) waker: Option<Waker>,
}
