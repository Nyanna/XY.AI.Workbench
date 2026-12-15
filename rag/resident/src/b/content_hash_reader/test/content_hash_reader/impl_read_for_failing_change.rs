use crate::b::content_hash_reader::content_hash_reader::tests::failing_change::FailingChange;
use std::io::ErrorKind;
use std::io::Read;
use std::io;
use std::result::Result::Err;
use std::io::Error;
use std::io::ErrorKind::PermissionDenied;
use std::io::Result;
impl Read for FailingChange {
    fn read(&mut self, _: &mut [u8]) -> Result<usize> {
        Err(Error::new(PermissionDenied, "denied"))
    }
}
