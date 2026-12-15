use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::a::to_lib_dtype::tests::cpu_ops::CpuOps;
use crate::a::d_type::DTypeD;
use crate::a::device_handle::DeviceHandle;
use crate::c::max_sim_error::MaxSimError;
use crate::b::tile_ops::TileOps;
use crate::c::tiled_max_sim::TiledMaxSim;
use std::convert::Into;
use std::default::Default;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::string::String;
use std::sync::Arc;
use std::sync::atomic::AtomicUsize;
use std::sync::atomic::Ordering;
use crate::a::device_handle::DeviceHandle::CpuHandle;
use std::sync::atomic::Ordering::SeqCst;

#[test]
fn construction_rules() {
    let calls = AtomicUsize::new(0);
    let open = |_: DeviceHandle| -> Result<Arc<dyn TileOps>, String> {
        calls.fetch_add(1, SeqCst);
        Ok(Arc::new(CpuOps::default()))
    };
    assert!(
        matches!(TiledMaxSim::new(DeviceHandle::CpuHandle, DTypeD::F16, 4, & open),
        Err(MaxSimError::Unavailable(_)))
    );
    assert!(
        matches!(TiledMaxSim::new(DeviceHandle::GpuHandle(0), DTypeD::BF16, 4, & open),
        Err(MaxSimError::Unavailable(_)))
    );
    assert_eq!(calls.load(Ordering::SeqCst), 0);
    let op = TiledMaxSim::new(CpuHandle, DTypeD::F32, 0, &open).unwrap();
    assert_eq!(op.tile_size(), 1);
    assert_eq!(op.precision(), DTypeD::F32);
    let failing = |_: DeviceHandle| -> Result<Arc<dyn TileOps>, String> {
        Err("no device".into())
    };
    assert!(
        matches!(TiledMaxSim::new(DeviceHandle::CpuHandle, DTypeD::F32, 4, & failing),
        Err(MaxSimError::Unavailable(_)))
    );
}
