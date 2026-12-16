use crate::b::manifest_error::ManifestError::StaleGeneration;
use crate::e::gpu_manager_error::GpuManagerError::Manifest as GpuManagerErrorManifest;
use crate::e::gpu_manager_error::GpuManagerError;
use crate::k::gpu_services::GpuServices;
use crate::l::inner_state::InnerState;
use crate::i::manifest::Manifest;
use crate::j::manifest_store::ManifestStore;
use crate::a::publish_attempts::PUBLISH_ATTEMPTS;
use crate::c::segment_spec::SegmentSpec;
use crate::j::state_state::StateState;
use crate::a::lock::lock;
use std::option::Option::Some;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::sync::Arc;

impl InnerState {
    /// Publishes a successor of the current manifest holding exactly `specs`.
    pub(crate) fn publish_manifest(
        &self,
        specs: &[SegmentSpec],
    ) -> Result<(), GpuManagerError> {
        let store = self.services.manifests();
        let mut attempt = 1;
        loop {
            let base = store.current();
            let next = store
                .successor(&base, specs.to_vec())
                .map_err(GpuManagerErrorManifest)?;
            match store.publish(next) {
                Ok(previous) => {
                    lock(&self.state).previous_manifest = Some(Arc::new(previous));
                    return Ok(());
                }
                Err(
                    StaleGeneration { .. },
                ) if attempt < PUBLISH_ATTEMPTS => {
                    attempt += 1;
                }
                Err(e) => return Err(GpuManagerErrorManifest(e)),
            }
        }
    }
}
