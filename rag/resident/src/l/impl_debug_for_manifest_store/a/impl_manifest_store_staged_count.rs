use crate::d::event::Event;
use crate::i::manifest::Manifest;
use crate::j::manifest_store::ManifestStore;
use crate::a::lock::lock;

impl ManifestStore {
    pub(crate) fn staged_count(&self) -> usize {
        lock(&self.staged).len()
    }
}
