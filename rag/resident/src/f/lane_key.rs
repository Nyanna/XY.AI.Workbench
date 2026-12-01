use crate::e::lane::Lane;

pub(crate) fn lane_key(lane: &Lane) -> usize {
    lane as *const Lane as usize
}
