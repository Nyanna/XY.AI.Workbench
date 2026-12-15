use crate::i::manifest::Manifest;
use crate::b::manifest_error::ManifestError;
use crate::h::manifest_inner::ManifestInner;
use crate::j::manifest_store::ManifestStore;
use arc_swap::Guard;
use std::clone::Clone;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::sync::Arc;
use std::sync::atomic::Ordering;
use crate::b::manifest_error::ManifestError::StaleGeneration;
use std::sync::atomic::Ordering::Relaxed;

impl ManifestStore {
    pub(crate) fn publish(&self, next: Manifest) -> Result<Manifest, ManifestError> {
        let got = next.generation();
        loop {
            let cur = self.current.load_full();
            if got <= cur.generation {
                return Err(StaleGeneration {
                    current: cur.generation,
                    got,
                });
            }
            if self.take_conflict() {
                self.retries.fetch_add(1, Relaxed);
                continue;
            }
            let prev = Guard::into_inner(
                self.current.compare_and_swap(&cur, Arc::clone(&next.inner)),
            );
            if Arc::ptr_eq(&prev, &cur) {
                self.notify(&prev, &next.inner);
                return Ok(Manifest { inner: prev });
            }
            self.retries.fetch_add(1, Relaxed);
        }
    }
}
