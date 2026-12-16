use crate::b::change_event::ChangeEvent;
use crate::h::manifest_inner::ManifestInner;
use crate::j::manifest_store::ManifestStore;
use crate::c::subscriber_slot::SubscriberSlot;
use crate::k::impl_manifest_store_publish::a::impl_manifest_store_notify::a::change_events::change_events;
use crate::a::lock::lock;
use crossbeam::channel::TrySendError::Disconnected;
use crossbeam::channel::TrySendError::Full;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::sync::atomic::Ordering::Relaxed;

impl ManifestStore {
    pub(crate) fn notify(&self, prev: &ManifestInner, next: &ManifestInner) {
        let mut subs = lock(&self.subscribers);
        if subs.is_empty() {
            return;
        }
        let events = change_events(prev, next);
        if events.is_empty() {
            return;
        }
        subs.retain(|slot| {
            for ev in &events {
                match slot.tx.try_send(*ev) {
                    Ok(()) => {}
                    Err(Full(_)) => {
                        slot.dropped.fetch_add(1, Relaxed);
                    }
                    Err(Disconnected(_)) => return false,
                }
            }
            true
        });
    }
}
