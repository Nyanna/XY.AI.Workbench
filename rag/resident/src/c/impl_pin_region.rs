use crate::b::pin::PinPin;

impl<R> PinPin<R> {
    pub(crate) fn region(&self) -> &R {
        self.region.as_ref().expect("region present until drop")
    }
}

#[cfg(test)]
#[path = "test/impl_pin_region.rs"]
mod tests;
