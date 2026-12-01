use crate::b::pin::Pin;
use crate::a::pin_count::PinCount;
use std::option::Option::Some;
use std::sync::mpsc::Sender;

impl<R> Pin<R> {
    pub(crate) fn with_release_channel(
        region: R,
        count: &PinCount,
        release_tx: Sender<R>,
    ) -> Pin<R> {
        let mut pin = Pin::new(region, count);
        pin.release_tx = Some(release_tx);
        pin
    }
}

#[cfg(test)]
#[path = "test/impl_pin_with_release_channel.rs"]
mod tests;
