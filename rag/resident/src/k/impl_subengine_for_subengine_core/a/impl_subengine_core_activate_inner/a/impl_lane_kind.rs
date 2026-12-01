use crate::e::lane::Lane;
use crate::b::lane_config::LaneConfig;
use crate::a::lane_kind::LaneKind;

impl Lane {
    pub(crate) fn kind(&self) -> LaneKind {
        self.cfg.kind
    }
}

#[cfg(test)]
#[path = "test/impl_lane_kind.rs"]
mod tests;
