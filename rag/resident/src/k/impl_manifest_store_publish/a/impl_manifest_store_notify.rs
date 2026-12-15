use crate::b::change_event::ChangeEvent;
use crate::a::change_kind::ChangeKind;
use crate::a::generation::Generation;
use crate::h::manifest_inner::ManifestInner;
use crate::j::manifest_store::ManifestStore;
use crate::a::segment_id::SegmentId;
use crate::c::segment_spec::SegmentSpec;
use crate::c::subscriber_slot::SubscriberSlot;
use crate::a::lock::lock;
use crossbeam::channel::TrySendError;
use std::cmp::PartialEq;
use std::collections::HashMap;
use std::iter::Iterator;
use std::option::Option::None;
use std::option::Option::Some;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::sync::atomic::Ordering;
use std::vec::Vec;
use crate::a::change_kind::ChangeKind::Added;
use crate::a::change_kind::ChangeKind::Changed;
use crossbeam::channel::TrySendError::Disconnected;
use crossbeam::channel::TrySendError::Full;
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

pub(crate) fn change_events(prev: &ManifestInner, next: &ManifestInner) -> Vec<ChangeEvent> {
    let before: HashMap<SegmentId, Generation> = prev
        .specs
        .iter()
        .map(|s| (s.id(), s.generation()))
        .collect();
    next.specs
        .iter()
        .filter_map(|s| {
            let kind = match before.get(&s.id()) {
                None => Added,
                Some(g) if *g != s.generation() => Changed,
                Some(_) => return None,
            };
            Some(ChangeEvent {
                kind,
                segment_id: s.id(),
                segment_generation: s.generation(),
                manifest_generation: next.generation,
            })
        })
        .collect()
}
