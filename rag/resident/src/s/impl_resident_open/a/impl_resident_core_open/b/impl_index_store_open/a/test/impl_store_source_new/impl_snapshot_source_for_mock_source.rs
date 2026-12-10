#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_store_source_new::tests::mock_source::MockSource;
use crate::d::snapshot::Snapshot;
use crate::e::snapshot_source::SnapshotSource;
use crate::a::snapshot_token::SnapshotToken;
use std::clone::Clone;
use std::cmp::PartialEq;
use std::ops::DerefMut;
use std::option::Option::None;
use std::option::Option;
use std::sync::atomic::Ordering;

impl SnapshotSource for MockSource {
    fn mark_saved(&self, token: SnapshotToken) {
        self.saved.lock().unwrap().push(token.0);
        let mut current = self.current.lock().unwrap();
        if current.as_ref().is_some_and(|s| s.token == token) {
            *current = None;
        }
    }

    fn snapshot(&self) -> Option<Snapshot> {
        let now = self.active.fetch_add(1, Ordering::SeqCst) + 1;
        self.max_active.fetch_max(now, Ordering::SeqCst);
        self.taken.fetch_add(1, Ordering::SeqCst);
        if !self.delay.is_zero() {
            std::thread::sleep(self.delay);
        }
        let result = if self.panic_once.swap(false, Ordering::SeqCst) {
            self.active.fetch_sub(1, Ordering::SeqCst);
            panic!("snapshot failure");
        } else {
            self.current.lock().unwrap().clone()
        };
        self.active.fetch_sub(1, Ordering::SeqCst);
        result
    }
}
