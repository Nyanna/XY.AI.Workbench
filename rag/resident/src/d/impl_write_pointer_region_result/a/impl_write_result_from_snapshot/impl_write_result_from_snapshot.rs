use crate::b::region_handle::RegionHandle;
use crate::a::state_snapshot::StateSnapshot;
use crate::c::write_result::WriteResult;

impl WriteResult {
    pub(crate) fn from_snapshot(region: RegionHandle, s: &StateSnapshot) -> WriteResult {
        let valid_len = s.valid_len();
        if s.overflow {
            WriteResult::Partial {
                region,
                valid_len,
                overflow_pos: s.overflow_min,
            }
        } else {
            WriteResult::Complete {
                region,
                len: valid_len,
            }
        }
    }
}
