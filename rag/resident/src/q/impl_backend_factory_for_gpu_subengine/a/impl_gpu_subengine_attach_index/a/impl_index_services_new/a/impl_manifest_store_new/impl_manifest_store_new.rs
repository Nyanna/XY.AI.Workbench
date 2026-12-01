use crate::d::event::Event;
use crate::i::manifest::Manifest;
use crate::h::manifest_inner::ManifestInner;
use crate::j::manifest_store::ManifestStore;
use crate::e::retired_manifest::RetiredManifest;
use crate::a::store_config::StoreConfig;
use crate::c::subscriber_slot::SubscriberSlot;
use arc_swap::ArcSwap;
use std::collections::VecDeque;
use std::sync::Arc;
use std::sync::Mutex;
use std::sync::atomic::AtomicU32;
use std::sync::atomic::AtomicU64;
use std::vec::Vec;

impl ManifestStore {
    pub(crate) fn new(config: StoreConfig) -> ManifestStore {
        ManifestStore {
            current: ArcSwap::new(Manifest::empty().inner),
            retire: Arc::new(Mutex::new(Vec::new())),
            staged: Mutex::new(VecDeque::new()),
            subscribers: Mutex::new(Vec::new()),
            config,
            pending_conflicts: AtomicU32::new(0),
            retries: AtomicU64::new(0),
        }
    }
}

#[cfg(test)]
#[path = "test/impl_manifest_store_new.rs"]
mod tests;
