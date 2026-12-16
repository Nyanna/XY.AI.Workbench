use std::fmt::Debug;
use std::fmt::Formatter;
use std::fmt::Result;
use crate::i::manifest::Manifest;
use std::fmt;

impl Debug for Manifest {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        f.debug_struct("Manifest")
            .field("generation", &self.generation())
            .field("segments", &self.len())
            .field("leases", &self.lease_count())
            .finish()
    }
}
