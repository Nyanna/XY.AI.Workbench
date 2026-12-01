use crate::e::lane::Lane;
use crate::b::lane_config::LaneConfig;
use crate::a::priority::Priority;

impl Lane {
    fn priority(&self) -> Priority {
        self.cfg.priority
    }
}
