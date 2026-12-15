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
use std::option::Option::None;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::sync::Arc;
use std::sync::Mutex;
use std::vec::Vec;
use crate::a::device_handle::DeviceHandle::CpuHandle;
use crate::a::device_handle::DeviceHandle::GpuHandle;
use crate::a::launch_outcome::LaunchOutcome::Hits;

#[test]
fn fused_unavailable_precisions() {
    let io: Arc<dyn FusedIo> = MockIo::new(vec![]);
    let iface = Arc::new(
        BatchInterface::new(Exec {
            outcome: Ok(Hits { hits: 0 }),
            specs: Arc::new(Mutex::new(Vec::new())),
        }),
    );
    for (device, dtype) in [
        (CpuHandle, DTypeD::F16),
        (GpuHandle(0), DTypeD::BF16),
    ] {
        let r = FusedMaxSim::new(
            device,
            dtype,
            Arc::clone(&iface),
            Arc::clone(&io),
            None,
        );
        assert!(matches!(r, Err(MaxSimError::Unavailable(_))));
    }
}
