use crate::a::stamp::Stamp;
use crate::b::stamp_signal::StampSignal;
use std::clone::Clone;
use std::sync::Arc;

#[derive(Clone)]
pub(crate) struct StampObserver {
    pub(crate) signal: Arc<StampSignal>,
    pub(crate) seen: Stamp,
}

#[cfg(test)]
#[path = "test/stamp_observer.rs"]
mod tests;
