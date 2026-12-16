use crate::a::pin_count::PinCount;
use crate::b::pin_pin::PinPin;
use std::clone::Clone;
use std::option::Option::None;
use std::option::Option::Some;
use std::sync::atomic::Ordering;

impl<R> PinPin<R> {
    pub(crate) fn new(region: R, count: &PinCount) -> PinPin<R> {
        count.0.fetch_add(1, Ordering::AcqRel);
        PinPin {
            region: Some(region),
            count: count.clone(),
            release_tx: None,
        }
    }
}

#[cfg(test)]
#[path = "test/impl_pin_pin_new.rs"]
mod tests;
