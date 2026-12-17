use crate::a::d_type_d::DTypeD;
use crate::h::encoder_profiles::EncoderProfiles;
use crate::q::gpu_encode_runner::GpuEncodeRunner;
use crate::p::gpu_subengine::GpuSubengine;
use crate::h::gpu_workspace::GpuWorkspace;
use crate::a::model_id::ModelId;
use crate::e::pending_encode::PendingEncode;
use crate::n::step_closer::StepCloser;
use crate::a::task_id::TaskId;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::load_gpu_encoder::tests::e5_model::e5_model;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::load_gpu_encoder::tests::test_closer::test_closer;
use crate::a::device_class::DeviceClass::Gpu;
use std::clone::Clone;
use std::collections::HashMap;
use std::option::Option::None;
use std::sync::Arc;
use std::sync::Mutex;

pub(crate) fn gpu_runner(sub: &Arc<GpuSubengine>) -> GpuEncodeRunner {
    let mut closer = test_closer();
    closer.device = Gpu(0);
    GpuEncodeRunner {
        sub: Arc::clone(sub),
        closer,
        encoders: vec![(DTypeD::F32, e5_model())],
        dimension: 384,
        pending: Mutex::new(HashMap::new()),
        workspace: None,
        profiles: None,
    }
}
