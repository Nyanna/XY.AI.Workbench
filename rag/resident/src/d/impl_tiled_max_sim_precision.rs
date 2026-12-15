use crate::a::d_type_d::DTypeD;
use crate::c::tiled_max_sim::TiledMaxSim;

impl TiledMaxSim {
    pub(crate) fn precision(&self) -> DTypeD {
        self.precision
    }
}
