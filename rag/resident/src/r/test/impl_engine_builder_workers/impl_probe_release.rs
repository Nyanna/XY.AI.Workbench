#[cfg(test)]
use crate::r::impl_engine_builder_workers::tests::probe::Probe;
use crate::a::lock::lock;
use std::ops::DerefMut;

impl Probe {
    pub(crate) fn release(&self) {
        *lock(&self.blocked) = false;
        self.wake.notify_all();
    }
}
