use crate::g::batch_interface::BatchInterface;
use crate::e::batch_spec::BatchSpec;
use crate::a::d_type::DTypeD;
use crate::a::device_handle::DeviceHandle;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::a::to_lib_dtype::tests::exec::Exec;
use crate::c::fused_io::FusedIo;
use crate::h::fused_max_sim::FusedMaxSim;
use crate::a::launch_outcome::LaunchOutcome;
use crate::c::max_sim_error::MaxSimError;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::a::to_lib_dtype::tests::mock_io::MockIo;
use crate::b::region_handle::RegionHandle;
use std::clone::Clone;
use std::option::Option;
use std::result::Result;
use std::string::String;
use std::sync::Arc;
use std::sync::Mutex;
use std::vec::Vec;
use crate::a::device_handle::DeviceHandle::GpuHandle;

pub(crate) fn fused(
    outcome: Result<LaunchOutcome, String>,
    io: &Arc<MockIo>,
    params: Option<RegionHandle>,
) -> (FusedMaxSim<Exec>, Arc<Mutex<Vec<BatchSpec>>>) {
    let specs = Arc::new(Mutex::new(Vec::new()));
    let iface = Arc::new(
        BatchInterface::new(Exec {
            outcome,
            specs: Arc::clone(&specs),
        }),
    );
    let io: Arc<dyn FusedIo> = io.clone();
    (
        FusedMaxSim::new(GpuHandle(0), DTypeD::F32, iface, io, params).unwrap(),
        specs,
    )
}
