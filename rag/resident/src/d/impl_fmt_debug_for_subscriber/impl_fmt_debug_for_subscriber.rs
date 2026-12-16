use std::fmt::Debug;
use std::fmt::Formatter;
use std::fmt::Result;
use crate::c::subscriber::Subscriber;
use std::fmt;

impl Debug for Subscriber {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        f.debug_struct("Subscriber").field("dropped", &self.dropped()).finish()
    }
}
