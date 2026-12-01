use crate::a::stamp::Stamp;
use crate::b::stamp_signal::StampSignal;
use std::collections::VecDeque;
use std::option::Option;
use std::sync::Arc;
use std::sync::Mutex;
use std::sync::atomic::AtomicU8;
use std::vec::Vec;

pub(crate) struct Scripted {
    pub(crate) script: Mutex<(VecDeque<Option<Stamp>>, Option<Stamp>)>,
    pub(crate) log: Mutex<Vec<&'static str>>,
    pub(crate) reads: AtomicU8,
    pub(crate) signal: Arc<StampSignal>,
}
