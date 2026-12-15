use crate::a::extensions::Extensions;
use std::fmt;
use std::fmt::Debug;
use std::fmt::Formatter;
use std::fmt::Result;

impl Debug for Extensions {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        f.debug_struct("Extensions").field("len", &self.len()).finish()
    }
}
