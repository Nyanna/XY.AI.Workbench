use crate::a::pin_count::PinCount;
use std::option::Option;
use std::sync::mpsc::Sender;

/// RAII pin on a region.
pub(crate) struct PinPin<R> {
    pub(crate) region: Option<R>,
    pub(crate) count: PinCount,
    pub(crate) release_tx: Option<Sender<R>>,
}
