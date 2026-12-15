use crate::b::pin::PinPin;
use crate::a::pin_count::PinCount;
use std::clone::Clone;
use std::option::Option::None;
use std::option::Option::Some;
use std::sync::atomic::Ordering;
use std::sync::atomic::Ordering::AcqRel;

impl<R> PinPin<R> {
    pub(crate) fn new(region: R, count: &PinCount) -> PinPin<R> {
        count.0.fetch_add(1, AcqRel);
        PinPin {
            region: Some(region),
            count: count.clone(),
            release_tx: None,
        }
    }
}

#[cfg(test)]
#[path = "test/impl_pin_new.rs"]
mod tests;
