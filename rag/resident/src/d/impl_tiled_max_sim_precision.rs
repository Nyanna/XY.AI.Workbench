use crate::a::d_type::DType;
use crate::c::tiled_max_sim::TiledMaxSim;

impl TiledMaxSim {
    pub(crate) fn precision(&self) -> DType {
        self.precision
    }
}
