use crate::g::address_map::AddressMap;
use crate::i::eviction::Eviction;
use crate::a::index_id::IndexId;
use crate::b::map_error::MapError;
use crate::h::mapping_store::MappingStore;
use crate::a::segment_id::SegmentId;
use log::warn;
use std::result::Result::Err;
use std::result::Result::Ok;
use crate::b::map_error::MapError::StaleMapping;

impl Eviction {
    pub(crate) fn publish_map(&self, first: AddressMap, segment: SegmentId) {
        let mut map = first;
        for attempt in 1..=MAP_PUBLISH_ATTEMPTS {
            match self.store.publish(map) {
                Ok(_) => return,
                Err(StaleMapping { .. }) if attempt < MAP_PUBLISH_ATTEMPTS => {
                    match self.store.next() {
                        Ok(mut next) => {
                            if !next.remove(segment) {
                                return;
                            }
                            map = next;
                        }
                        Err(e) => {
                            warn!(
                                "eviction index={} segment={} map not republished: {e}",
                                self.index, segment.0
                            );
                            return;
                        }
                    }
                }
                Err(e) => {
                    warn!(
                        "eviction index={} segment={} map not published: {e}", self
                        .index, segment.0
                    );
                    return;
                }
            }
        }
    }
}

pub(crate) const MAP_PUBLISH_ATTEMPTS: u32 = 3;
