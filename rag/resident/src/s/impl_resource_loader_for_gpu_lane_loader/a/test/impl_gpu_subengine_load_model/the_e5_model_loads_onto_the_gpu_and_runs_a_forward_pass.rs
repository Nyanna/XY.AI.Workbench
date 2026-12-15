use crate::a::device_handle::DeviceHandle;
use crate::a::device_kind::DeviceKind;
use crate::c::encoder::Encoder;
use crate::q::gpu_device_manager::GpuDeviceManager;
use crate::f::gpu_error::GpuError;
use crate::i::gpu_shared::GpuShared;
use crate::p::gpu_subengine::GpuSubengine;
use crate::e::init_request::InitRequest;
use crate::d::lease_resource::LeaseResource;
use crate::d::load_ticket::LoadTicket;
use crate::d::loaded_encoder::LoadedEncoder;
use crate::c::model_descriptor::ModelDescriptor;
use crate::a::model_id::ModelId;
use crate::a::transformer_error::TransformerError;
use crate::b::transformer_model::TransformerModel;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::impl_gpu_subengine_load_model::tests::e5_descriptor::e5_descriptor;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::impl_gpu_subengine_load_model::tests::real_gpu::real_gpu;
use std::clone::Clone;
use std::iter::Iterator;
use std::sync::Arc;
use std::time::Instant;
use crate::e::init_request::InitRequest::Ready;
use crate::e::init_request::InitRequest::Started;

#[test]
fn the_e5_model_loads_onto_the_gpu_and_runs_a_forward_pass() {
    let (_shared, manager) = real_gpu();
    let sub = manager.subengine(0).expect("device 0 is usable");
    let model = ModelId::new("e5");
    let descriptor = e5_descriptor();
    let dim = descriptor.dimension;
    sub.register_model(model.clone(), Arc::new(descriptor)).unwrap();
    match sub.request_model(&model, 1, Instant::now()).unwrap() {
        Started(ticket) => {
            sub.load_model(&model, ticket, Instant::now()).unwrap()
        }
        _ => panic!("the first request starts the load"),
    }
    let lease = match sub.request_model(&model, 2, Instant::now()).unwrap() {
        Ready(lease) => lease,
        _ => panic!("the loaded model is ready"),
    };
    assert_eq!(lease.handle.class, DeviceKind::GpuKind);
    let transformer = &lease.handle.encoder.model;
    assert_eq!(transformer.device(), DeviceHandle::GpuHandle(0));
    assert!(transformer.device.is_cuda(), "weights live on a CUDA device");
    let ids = [0u32, 33600, 31, 5, 2];
    let mask = [1u32; 5];
    let hidden = transformer.encode(&ids, &mask, 1, ids.len()).unwrap();
    assert_eq!(hidden.len(), ids.len() * dim);
    assert!(hidden.iter().any(| v | * v != 0.0));
}
