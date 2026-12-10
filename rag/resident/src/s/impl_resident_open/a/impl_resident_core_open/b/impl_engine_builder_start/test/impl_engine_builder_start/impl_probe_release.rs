#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::impl_engine_builder_start::tests::probe::Probe;
use crate::a::lock::lock;
use std::ops::DerefMut;

impl Probe {
    pub(crate) fn release(&self) {
        *lock(&self.blocked) = false;
        self.wake.notify_all();
    }
}
