#[cfg(test)]
use crate::b::content_hash_reader::content_hash_reader::tests::failing_change::FailingChange;
use std::io::ErrorKind;
use std::io::Read;
use std::io;
use std::result::Result::Err;

impl Read for FailingChange {
    fn read(&mut self, _: &mut [u8]) -> io::Result<usize> {
        Err(io::Error::new(ErrorKind::PermissionDenied, "denied"))
    }
}
