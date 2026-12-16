use std::default::Default;
use std::sync::atomic::AtomicUsize;

#[derive(Default)]
pub(crate) struct Recorder {
    pub(crate) runs: AtomicUsize,
    pub(crate) collects: AtomicUsize,
    pub(crate) streams: AtomicUsize,
}
