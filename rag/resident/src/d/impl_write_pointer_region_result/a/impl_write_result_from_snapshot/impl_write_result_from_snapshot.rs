use crate::b::region_handle::RegionHandle;
use crate::a::state_snapshot::StateSnapshot;
use crate::c::write_result::WriteResult;
use crate::c::write_result::WriteResult::Complete;
use crate::c::write_result::WriteResult::Partial;

impl WriteResult {
    pub(crate) fn from_snapshot(region: RegionHandle, s: &StateSnapshot) -> WriteResult {
        let valid_len = s.valid_len();
        if s.overflow {
            Partial {
                region,
                valid_len,
                overflow_pos: s.overflow_min,
            }
        } else {
            Complete {
                region,
                len: valid_len,
            }
        }
    }
}
