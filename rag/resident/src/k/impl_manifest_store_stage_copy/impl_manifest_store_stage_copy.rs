use crate::d::event::Event;
use crate::e::lane::Lane;
use crate::c::lane_error::LaneError;
use crate::i::manifest::Manifest;
use crate::j::manifest_store::ManifestStore;
use crate::a::sync_error_manifest::SyncErrorManifest;
use std::ops::FnOnce;
use std::result::Result::Ok;
use std::result::Result;
use std::string::String;
use std::string::ToString;

impl ManifestStore {
    pub(crate) fn stage_copy<F>(
        &self,
        lane: &mut Lane,
        enqueue: F,
        next: Manifest,
    ) -> Result<(), SyncErrorManifest>
    where
        F: FnOnce(&mut Lane) -> Result<(), String>,
    {
        enqueue(lane).map_err(|cause| SyncErrorManifest { cause })?;
        let event = lane
            .record_event()
            .map_err(|e| SyncErrorManifest { cause: e.to_string() })?;
        self.stage(next, event);
        Ok(())
    }
}
