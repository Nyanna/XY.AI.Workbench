use crate::b::content_hash_reader::content_hash_reader::tests::flaky::Flaky;
use std::cmp::Ord;
use std::convert::From;
use std::io::ErrorKind;
use std::io::Read;
use std::io;
use std::ops::Index;
use std::ops::IndexMut;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::io::Error;
use std::io::ErrorKind::Interrupted;
use std::io::Result;

impl Read for Flaky {
    fn read(&mut self, out: &mut [u8]) -> Result<usize> {
        if self.interrupt_next {
            self.interrupt_next = false;
            return Err(Error::from(Interrupted));
        }
        self.interrupt_next = true;
        let n = out.len().min(3).min(self.data.len() - self.pos);
        out[..n].copy_from_slice(&self.data[self.pos..self.pos + n]);
        self.pos += n;
        Ok(n)
    }
}
