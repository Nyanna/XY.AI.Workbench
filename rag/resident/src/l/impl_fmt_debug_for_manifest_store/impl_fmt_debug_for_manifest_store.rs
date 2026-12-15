use crate::i::manifest::Manifest;
use crate::j::manifest_store::ManifestStore;
use std::fmt;
use std::fmt::Debug;
use std::fmt::Formatter;
use std::fmt::Result;

impl Debug for ManifestStore {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        f.debug_struct("ManifestStore")
            .field("generation", &self.current().generation())
            .field("staged", &self.staged_count())
            .field("retired", &self.retired_count())
            .finish()
    }
}
