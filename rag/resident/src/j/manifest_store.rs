use crate::d::event::Event;
use crate::i::manifest::Manifest;
use crate::h::manifest_inner::ManifestInner;
use crate::f::retire_queue::RetireQueue;
use crate::a::store_config::StoreConfig;
use crate::c::subscriber_slot::SubscriberSlot;
use arc_swap::ArcSwap;
use std::collections::VecDeque;
use std::sync::Arc;
use std::sync::Mutex;
use std::sync::atomic::AtomicU32;
use std::sync::atomic::AtomicU64;
use std::vec::Vec;

pub(crate) struct ManifestStore {
    pub(crate) current: ArcSwap<ManifestInner>,
    pub(crate) retire: Arc<RetireQueue>,
    pub(crate) staged: Mutex<VecDeque<(Manifest, Event)>>,
    pub(crate) subscribers: Mutex<Vec<SubscriberSlot>>,
    pub(crate) config: StoreConfig,
    pub(crate) pending_conflicts: AtomicU32,
    pub(crate) retries: AtomicU64,
}

#[cfg(test)]
#[path = "test/manifest_store.rs"]
mod tests;
