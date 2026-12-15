use crate::a::epoch::Epoch;
use crate::e::gpu_manager_error::GpuManagerError;
use crate::k::gpu_services::GpuServices;
use crate::l::inner_state::InnerState;
use crate::a::publish_attempts::PUBLISH_ATTEMPTS;
use crate::c::segment_table::SegmentTable;
use crate::g::table_swap::TableSwap;
use crate::c::table_swap_error::TableSwapError;
use std::ops::FnMut;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use crate::c::table_swap_error::TableSwapError::StaleMapping;
use crate::e::gpu_manager_error::GpuManagerError::Publish;

impl InnerState {
    /// Publishes a successor of the current table after `edit`; retries on a stale epoch.
    pub(crate) fn publish_table(
        &self,
        mut edit: impl FnMut(&mut SegmentTable),
    ) -> Result<Epoch, GpuManagerError> {
        let swap = self.services.table_swap();
        let mut attempt = 1;
        loop {
            let mut table = swap.next_table();
            edit(&mut table);
            match swap.publish(table) {
                Ok(epoch) => return Ok(epoch),
                Err(
                    StaleMapping { .. },
                ) if attempt < PUBLISH_ATTEMPTS => {
                    attempt += 1;
                }
                Err(e) => return Err(Publish(e)),
            }
        }
    }
}
