use crate::e::gpu_manager_error::GpuManagerError::Slot;
use crate::a::addr::Addr;
use crate::e::gpu_manager_error::GpuManagerError;
use crate::l::inner_state::InnerState;
use crate::g::record_record::RecordRecord;
use crate::a::segment_id::SegmentId;
use crate::c::segment_spec::SegmentSpec;
use crate::c::segment_view::SegmentView;
use crate::c::slot_error::SlotError;
use crate::j::state_state::StateState;
use crate::a::lock::lock;
use std::iter::Iterator;
use std::option::Option::Some;
use std::option::Option;
use std::result::Result::Ok;
use std::result::Result;
use std::vec::Vec;

impl InnerState {
    /// Specs of all published records except `skip`, plus `extra`.
    pub(crate) fn manifest_specs(
        &self,
        skip: &[SegmentId],
        extra: Option<(SegmentId, &SegmentView, Addr)>,
    ) -> Result<Vec<SegmentSpec>, GpuManagerError> {
        let state = lock(&self.state);
        let mut specs = Vec::with_capacity(state.records.len() + 1);
        for record in state.records.iter().filter(|r| !skip.contains(&r.id)) {
            let spec = SegmentSpec::from_view(
                    record.id,
                    &record.view,
                    record.device_base,
                )
                .map_err(Slot)?;
            specs.push(spec);
        }
        if let Some((id, view, base)) = extra {
            specs
                .push(
                    SegmentSpec::from_view(id, view, base)
                        .map_err(Slot)?,
                );
        }
        Ok(specs)
    }
}
