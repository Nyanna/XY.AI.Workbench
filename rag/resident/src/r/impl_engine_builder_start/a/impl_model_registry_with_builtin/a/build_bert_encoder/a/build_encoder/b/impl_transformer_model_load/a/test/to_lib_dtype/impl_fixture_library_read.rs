#[cfg(test)]
use crate::k::fixture_or_skip::a::fixture_library_fn::a::fixture_library::FixtureLibrary;
use std::vec::Vec;

impl FixtureLibrary {
    pub(crate) fn read(&self) -> Vec<u8> {
            self.stream.clone_dtoh(&self.buf).unwrap()
        }
}
