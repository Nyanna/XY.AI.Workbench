#[cfg(test)]
use crate::k::fixture_or_skip::a::fixture_library_fn::a::fixture_library::FixtureLibrary;

impl FixtureLibrary {
    pub(crate) fn write(&mut self, data: &[u8]) {
            self.stream.memcpy_htod(data, &mut self.buf).unwrap();
        }
}
