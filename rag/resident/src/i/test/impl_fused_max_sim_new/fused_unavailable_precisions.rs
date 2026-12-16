use crate::a::device_handle::DeviceHandle::Cpu;
use crate::a::device_handle::DeviceHandle::Gpu;
use crate::a::launch_outcome::LaunchOutcome::Hits;
use crate::g::batch_interface::BatchInterface;
use crate::e::batch_spec::BatchSpec;
use crate::a::d_type_d::DTypeD;
use crate::i::impl_fused_max_sim_new::tests::exec::Exec;
use crate::c::fused_io::FusedIo;
use crate::h::fused_max_sim::FusedMaxSim;
use crate::c::max_sim_error::MaxSimError;
use crate::i::impl_fused_max_sim_new::tests::mock_io::MockIo;
use crate::b::region_handle::RegionHandle;
use std::clone::Clone;
use std::option::Option::None;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::sync::Arc;
use std::sync::Mutex;
use std::vec::Vec;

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
        (Cpu, DTypeD::F16),
        (Gpu(0), DTypeD::BF16),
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
