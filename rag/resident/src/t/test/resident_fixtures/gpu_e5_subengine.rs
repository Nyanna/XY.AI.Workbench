use crate::e::init_request::InitRequest;
use crate::p::gpu_subengine::GpuSubengine;
use crate::q::gpu_device_manager::GpuDeviceManager;
use crate::t::resident_fixtures::e5_descriptor::e5_descriptor;
use crate::t::resident_fixtures::e5_model::e5_model;
use crate::t::resident_fixtures::real_gpu::real_gpu;
use std::sync::Arc;
use std::time::Instant;

/// Sub-engine of GPU 0 with the e5 model registered and, if `load`, loaded; keep the manager
/// alive as long as the sub-engine.
pub(crate) fn gpu_e5_subengine(load: bool) -> (GpuDeviceManager, Arc<GpuSubengine>) {
    let (_shared, manager) = real_gpu();
    let sub = manager.subengine(0).expect("device 0 is usable");
    sub.register_model(e5_model(), Arc::new(e5_descriptor())).unwrap();
    if load {
        match sub.request_model(&e5_model(), 1, Instant::now()).unwrap() {
            InitRequest::Started(ticket) => sub.load_model(&e5_model(), ticket, Instant::now()).unwrap(),
            _ => panic!("the first request starts the load"),
        }
    }
    (manager, sub)
}
