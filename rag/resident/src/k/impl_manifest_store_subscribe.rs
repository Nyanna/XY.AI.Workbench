use crate::b::change_event::ChangeEvent;
use crate::j::manifest_store::ManifestStore;
use crate::a::store_config::StoreConfig;
use crate::c::subscriber::Subscriber;
use crate::c::subscriber_slot::SubscriberSlot;
use crate::a::lock::lock;
use crossbeam::channel::bounded;
use std::clone::Clone;
use std::cmp::Ord;
use std::sync::Arc;
use std::sync::atomic::AtomicU64;

impl ManifestStore {
    pub(crate) fn subscribe(&self) -> Subscriber {
        let (tx, rx) = bounded(self.config.subscriber_buffer.max(1));
        let dropped = Arc::new(AtomicU64::new(0));
        lock(&self.subscribers)
            .push(SubscriberSlot {
                tx,
                dropped: Arc::clone(&dropped),
            });
        Subscriber { rx, dropped }
    }
}
