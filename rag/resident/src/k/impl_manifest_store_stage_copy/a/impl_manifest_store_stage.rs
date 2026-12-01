use crate::d::event::Event;
use crate::i::manifest::Manifest;
use crate::j::manifest_store::ManifestStore;
use crate::a::lock::lock;

impl ManifestStore {
    pub(crate) fn stage(&self, next: Manifest, event: Event) {
        lock(&self.staged).push_back((next, event));
    }
}
