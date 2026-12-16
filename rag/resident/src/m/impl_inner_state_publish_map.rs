use crate::g::address_map::AddressMap;
use crate::a::epoch::Epoch;
use crate::e::gpu_manager_error::GpuManagerError;
use crate::k::gpu_services::GpuServices;
use crate::l::inner_state::InnerState;
use crate::b::map_error::MapError;
use crate::h::mapping_store::MappingStore;
use crate::a::publish_attempts::PUBLISH_ATTEMPTS;
use crate::e::gpu_manager_error::GpuManagerError::Mapping;
use crate::b::map_error::MapError::StaleMapping;
use std::ops::FnMut;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;

impl InnerState {
    /// Publishes a successor of the current map after `edit`; retries on a stale epoch.
    pub(crate) fn publish_map(
        &self,
        mut edit: impl FnMut(&mut AddressMap) -> Result<(), MapError>,
    ) -> Result<Epoch, GpuManagerError> {
        let store = self.services.mapping_store();
        let mut attempt = 1;
        loop {
            let mut map = store.next().map_err(Mapping)?;
            edit(&mut map).map_err(Mapping)?;
            match store.publish(map) {
                Ok(epoch) => return Ok(epoch),
                Err(StaleMapping { .. }) if attempt < PUBLISH_ATTEMPTS => {
                    attempt += 1;
                }
                Err(e) => return Err(Mapping(e)),
            }
        }
    }
}
