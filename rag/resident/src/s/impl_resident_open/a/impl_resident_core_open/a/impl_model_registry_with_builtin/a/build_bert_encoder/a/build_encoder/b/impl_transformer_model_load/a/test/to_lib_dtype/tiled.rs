use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::a::to_lib_dtype::tests::cpu_ops::CpuOps;
use crate::a::d_type::DType;
use crate::a::device_handle::DeviceHandle;
use crate::c::max_sim_error::MaxSimError;
use crate::b::tile_ops::TileOps;
use crate::c::tiled_max_sim::TiledMaxSim;
use std::clone::Clone;
use std::result::Result::Ok;
use std::sync::Arc;
use crate::a::device_handle::DeviceHandle::Cpu;

pub(crate) fn tiled(ops: &Arc<CpuOps>, tile: usize) -> TiledMaxSim {
    let ops = Arc::clone(ops);
    TiledMaxSim::new(
            Cpu,
            DType::F32,
            tile,
            &move |_| {
                let o: Arc<dyn TileOps> = ops.clone();
                Ok(o)
            },
        )
        .unwrap()
}
