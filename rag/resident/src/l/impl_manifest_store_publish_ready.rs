use crate::d::event::Event;
use crate::b::event_error::EventError;
use crate::i::manifest::Manifest;
use crate::b::manifest_error::ManifestError;
use crate::j::manifest_store::ManifestStore;
use crate::a::lock::lock;
use log::warn;
use std::mem::drop;
use std::option::Option::None;
use std::option::Option::Some;
use std::result::Result::Err;
use std::result::Result::Ok;

impl ManifestStore {
    pub(crate) fn publish_ready(&self) -> usize {
        let mut queue = lock(&self.staged);
        let mut published = 0;
        loop {
            let ready = match queue.front() {
                None => break,
                Some((_, event)) => {
                    match event.is_complete() {
                        Ok(done) => done,
                        Err(e) => {
                            log::warn!("staged manifest event failed: {e}");
                            false
                        }
                    }
                }
            };
            if !ready {
                break;
            }
            let Some((next, _)) = queue.pop_front() else {
                break;
            };
            match self.publish(next) {
                Ok(prev) => {
                    published += 1;
                    drop(prev);
                }
                Err(e) => log::warn!("staged manifest discarded: {e}"),
            }
        }
        published
    }
}
