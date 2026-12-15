use crate::a::d_type::DTypeD;
use crate::c::tiled_max_sim::TiledMaxSim;

impl TiledMaxSim {
    pub(crate) fn precision(&self) -> DTypeD {
        self.precision
    }
}
