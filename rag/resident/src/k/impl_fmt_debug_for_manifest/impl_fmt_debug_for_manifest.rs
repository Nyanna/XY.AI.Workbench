use crate::i::manifest::Manifest;
use std::fmt;

impl fmt::Debug for Manifest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Manifest")
            .field("generation", &self.generation())
            .field("segments", &self.len())
            .field("leases", &self.lease_count())
            .finish()
    }
}
