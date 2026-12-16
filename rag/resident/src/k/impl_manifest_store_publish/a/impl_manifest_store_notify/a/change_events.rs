use crate::b::change_event::ChangeEvent;
use crate::a::generation::Generation;
use crate::h::manifest_inner::ManifestInner;
use crate::a::segment_id::SegmentId;
use crate::c::segment_spec::SegmentSpec;
use crate::a::change_kind::ChangeKind::Added;
use crate::a::change_kind::ChangeKind::Changed;
use std::cmp::PartialEq;
use std::collections::HashMap;
use std::iter::Iterator;
use std::option::Option::None;
use std::option::Option::Some;
use std::vec::Vec;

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
