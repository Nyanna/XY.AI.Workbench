use crate::b::pin::Pin;
use crate::a::pin_count::PinCount;
use std::clone::Clone;
use std::option::Option::None;
use std::option::Option::Some;
use std::sync::atomic::Ordering;
use std::sync::atomic::Ordering::AcqRel;

impl<R> Pin<R> {
    pub(crate) fn new(region: R, count: &PinCount) -> Pin<R> {
        count.0.fetch_add(1, AcqRel);
        Pin {
            region: Some(region),
            count: count.clone(),
            release_tx: None,
        }
    }
}

#[cfg(test)]
#[path = "test/impl_pin_new.rs"]
mod tests;
