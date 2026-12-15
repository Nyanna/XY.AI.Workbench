use crate::a::pin_count::PinCount;
use crate::b::pin_pin::PinPin;
use std::option::Option::Some;
use std::sync::mpsc::Sender;

impl<R> PinPin<R> {
    pub(crate) fn with_release_channel(
        region: R,
        count: &PinCount,
        release_tx: Sender<R>,
    ) -> PinPin<R> {
        let mut pin = PinPin::new(region, count);
        pin.release_tx = Some(release_tx);
        pin
    }
}

#[cfg(test)]
#[path = "test/impl_pin_pin_with_release_channel.rs"]
mod tests;
