use crate::b::region_handle::RegionHandle;
use crate::a::state_snapshot::StateSnapshot;
use crate::c::write_pointer_region::WritePointerRegion;
use crate::c::write_result::WriteResult;
use crate::a::write_state::WriteState;
use std::option::Option::None;

impl WritePointerRegion {
    pub(crate) fn result(&self) -> WriteResult {
        let snapshot = self.state.snapshot();
        if snapshot.overflow {
            self.state.log_once(snapshot.overflow_min, None);
        }
        WriteResult::from_snapshot(self.region, &snapshot)
    }
}
