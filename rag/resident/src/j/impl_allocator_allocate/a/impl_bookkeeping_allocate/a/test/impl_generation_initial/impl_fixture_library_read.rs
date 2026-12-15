use crate::j::impl_allocator_allocate::a::impl_bookkeeping_allocate::a::impl_generation_initial::tests::fixture_library::FixtureLibrary;
use std::vec::Vec;

impl FixtureLibrary {
    pub(crate) fn read(&self) -> Vec<u8> {
            self.stream.clone_dtoh(&self.buf).unwrap()
        }
}
