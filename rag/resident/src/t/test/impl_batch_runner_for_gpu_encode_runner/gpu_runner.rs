use crate::a::d_type::DType;
use crate::p::gpu_subengine::GpuSubengine;
use crate::t::device_class::DeviceClass;
use crate::t::gpu_encode_runner::GpuEncodeRunner;
use crate::t::resident_fixtures::e5_model::e5_model;
use crate::t::resident_fixtures::test_closer::test_closer;
use std::collections::HashMap;
use std::sync::Arc;
use std::sync::Mutex;
pub(crate) fn gpu_runner(sub: &Arc<GpuSubengine>) -> GpuEncodeRunner {
    let mut closer = test_closer();
    closer.device = DeviceClass::Gpu(0);
    GpuEncodeRunner {
        sub: Arc::clone(sub),
        closer,
        encoders: vec![(DType::F32, e5_model())],
        dimension: 384,
        pending: Mutex::new(HashMap::new()),
        workspace: None,
    }
}
