use crate::b::manifest_error::ManifestError::DuplicateSegment;
use crate::b::manifest_error::ManifestError::GenerationOverflow;
use crate::i::manifest::Manifest;
use crate::b::manifest_error::ManifestError;
use crate::h::manifest_inner::ManifestInner;
use crate::j::manifest_store::ManifestStore;
use crate::b::region_handle::RegionHandle;
use crate::e::retired_manifest::RetiredManifest;
use crate::a::segment_id::SegmentId;
use crate::c::segment_spec::SegmentSpec;
use crate::g::segment_state::SegmentState;
use std::clone::Clone;
use std::collections::HashMap;
use std::collections::HashSet;
use std::iter::Iterator;
use std::ops::Index;
use std::option::Option::Some;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::sync::Arc;
use std::vec::Vec;

impl ManifestStore {
    pub(crate) fn successor(
        &self,
        base: &Manifest,
        specs: Vec<SegmentSpec>,
    ) -> Result<Manifest, ManifestError> {
        let generation = base
            .generation()
            .checked_add(1)
            .ok_or(GenerationOverflow)?;
        let mut seen = HashSet::with_capacity(specs.len());
        for s in &specs {
            if !seen.insert(s.id()) {
                return Err(DuplicateSegment(s.id()));
            }
        }
        let base_index: HashMap<SegmentId, usize> = base
            .inner
            .specs
            .iter()
            .enumerate()
            .map(|(i, s)| (s.id(), i))
            .collect();
        let states = specs
            .iter()
            .map(|s| match base_index.get(&s.id()) {
                Some(&i) if base.inner.states[i].same_region(&s.region()) => {
                    Arc::clone(&base.inner.states[i])
                }
                _ => Arc::new(SegmentState::new(s.region(), Arc::clone(&self.retire))),
            })
            .collect();
        Ok(Manifest::from_parts(generation, specs, states))
    }
}
