use crate::i::impl_fused_max_sim_new::tests::cpu_ops::CpuOps;
use crate::a::d_type_d::DTypeD;
use crate::a::device_handle::DeviceHandle;
use crate::c::max_sim_error::MaxSimError;
use crate::b::tile_ops::TileOps;
use crate::c::tiled_max_sim::TiledMaxSim;
use std::clone::Clone;
use std::result::Result::Ok;
use std::sync::Arc;

pub(crate) fn tiled(ops: &Arc<CpuOps>, tile: usize) -> TiledMaxSim {
    let ops = Arc::clone(ops);
    TiledMaxSim::new(
        DeviceHandle::Cpu,
        DTypeD::F32,
        tile,
        &move |_| {
                let o: Arc<dyn TileOps> = ops.clone();
                Ok(o)
            },
        )
        .unwrap()
}
