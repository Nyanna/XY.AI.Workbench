use crate::a::d_type_d::DTypeD;
use crate::a::device_handle::DeviceHandle;
use crate::a::device_kind::DeviceKind;
use crate::c::max_sim_error::MaxSimError;
use crate::b::tile_ops::TileOps;
use crate::c::tiled_max_sim::TiledMaxSim;
use crate::c::has_scoring_kernel::has_scoring_kernel;
use crate::c::max_sim_error::MaxSimError::Unavailable;
use std::cmp::Ord;
use std::ops::Fn;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::string::String;
use std::sync::Arc;

impl TiledMaxSim {
    pub(crate) fn new(
        device: DeviceHandle,
        precision: DTypeD,
        tile_size: usize,
        open: &dyn Fn(DeviceHandle) -> Result<Arc<dyn TileOps>, String>,
    ) -> Result<TiledMaxSim, MaxSimError> {
        if !has_scoring_kernel(device.kind(), precision) {
            return Err(
                Unavailable(
                    format!(
                        "precision {precision:?} not available on {:?}", device.kind()
                    ),
                ),
            );
        }
        let ops = open(device).map_err(Unavailable)?;
        Ok(TiledMaxSim {
            device,
            precision,
            tile_size: tile_size.max(1),
            ops,
        })
    }
}
