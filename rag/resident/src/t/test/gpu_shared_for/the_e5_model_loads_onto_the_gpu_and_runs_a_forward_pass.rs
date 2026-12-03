use crate::a::device_handle::DeviceHandle;
use crate::a::device_kind::DeviceKind;
use crate::a::model_id::ModelId;
use crate::e::init_request::InitRequest;
use crate::t::resident_fixtures::real_gpu::real_gpu;
use crate::t::resident_fixtures::e5_descriptor::e5_descriptor;
use std::sync::Arc;
use std::time::Instant;
#[test]
fn the_e5_model_loads_onto_the_gpu_and_runs_a_forward_pass() {
    let (_shared, manager) = real_gpu();
    let sub = manager.subengine(0).expect("device 0 is usable");
    let model = ModelId::new("e5");
    let descriptor = e5_descriptor();
    let dim = descriptor.dimension;
    sub.register_model(model.clone(), Arc::new(descriptor)).unwrap();
    match sub.request_model(&model, 1, Instant::now()).unwrap() {
        InitRequest::Started(ticket) => {
            sub.load_model(&model, ticket, Instant::now()).unwrap()
        }
        _ => panic!("the first request starts the load"),
    }
    let lease = match sub.request_model(&model, 2, Instant::now()).unwrap() {
        InitRequest::Ready(lease) => lease,
        _ => panic!("the loaded model is ready"),
    };
    assert_eq!(lease.handle.class, DeviceKind::Gpu);
    let transformer = &lease.handle.encoder.model;
    assert_eq!(transformer.device(), DeviceHandle::Gpu(0));
    assert!(transformer.device.is_cuda(), "weights live on a CUDA device");
    let ids = [0u32, 33600, 31, 5, 2];
    let mask = [1u32; 5];
    let hidden = transformer.encode(&ids, &mask, 1, ids.len()).unwrap();
    assert_eq!(hidden.len(), ids.len() * dim);
    assert!(hidden.iter().any(| v | * v != 0.0));
}
