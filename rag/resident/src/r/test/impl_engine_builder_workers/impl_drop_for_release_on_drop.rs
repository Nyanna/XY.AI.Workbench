#[cfg(test)]
use crate::r::impl_engine_builder_workers::tests::probe::Probe;
#[cfg(test)]
use crate::r::impl_engine_builder_workers::tests::release_on_drop::ReleaseOnDrop;
use std::ops::Drop;

impl Drop for ReleaseOnDrop {
    fn drop(&mut self) {
        self.0.release();
    }
}
