use crate::j::impl_allocator_allocate::a::impl_bookkeeping_allocate::a::impl_generation_initial::tests::fixture_library::FixtureLibrary;

impl FixtureLibrary {
    pub(crate) fn write(&mut self, data: &[u8]) {
            self.stream.memcpy_htod(data, &mut self.buf).unwrap();
        }
}
