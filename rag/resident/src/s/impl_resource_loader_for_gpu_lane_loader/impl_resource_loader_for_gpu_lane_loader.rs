use crate::a::batch_limit::BatchLimit;
use crate::a::device_handle::DeviceHandle;
use crate::c::encoder::Encoder;
use crate::l::engine_step::EngineStep;
use crate::g::gpu_completion::GpuCompletion;
use crate::f::gpu_error::GpuError;
use crate::q::gpu_lane_loader::GpuLaneLoader;
use crate::h::gpu_lane_resource::GpuLaneResource;
use crate::p::gpu_subengine::GpuSubengine;
use crate::e::init_request::InitRequest;
use crate::h::lane_resource_config::LaneResourceConfig;
use crate::d::lease_resource::LeaseResource;
use crate::d::load_ticket::LoadTicket;
use crate::d::loaded_encoder::LoadedEncoder;
use crate::a::model_id::ModelId;
use crate::h::op_meta::OpMeta;
use crate::d::queue::Queue;
use crate::m::resident_step::ResidentStep;
use crate::c::resident_task::ResidentTask;
use crate::b::resident_task_error::ResidentTaskError;
use crate::a::resource_kind::ResourceKind;
use crate::a::resource_loader::ResourceLoader;
use crate::b::subengine_notifier::SubengineNotifier;
use crate::b::transformer_model::TransformerModel;
use std::clone::Clone;
use std::convert::TryFrom;
use std::iter::Iterator;
use std::ops::Fn;
use std::option::Option::Some;
use std::result::Result::Err;
use std::result::Result;
use std::string::String;
use std::string::ToString;
use std::sync::Arc;
use std::time::Instant;
use crate::a::batch_limit::BatchLimit::Tokens;
use crate::e::init_request::InitRequest::Backoff;
use crate::e::init_request::InitRequest::Loading;
use crate::e::init_request::InitRequest::Ready;
use crate::e::init_request::InitRequest::Started;
use crate::e::init_request::InitRequest::Unavailable;
impl ResourceLoader<GpuLaneResource<OpMeta, ResidentStep>> for GpuLaneLoader {
    fn load(&self) -> Result<GpuLaneResource<OpMeta, ResidentStep>, String> {
        let mut limit = self.limit.clone();
        for (position, model) in self.encoders.iter().enumerate() {
            let pad = load_gpu_encoder(&self.sub, model)?;
            if let (0, Tokens { pad_token_id, .. }) = (
                position,
                &mut limit,
            ) {
                *pad_token_id = pad;
            }
        }
        self.runner.activate()?;
        let cfg = LaneResourceConfig {
            own: Arc::clone(&self.own),
            shared: self.shared.clone(),
            filter: Arc::clone(&self.filter),
            completion: Some(Arc::clone(&self.completion)),
            limit,
            notifier: self.notifier.clone(),
            kind: self.kind,
            device: self.sub.device(),
        };
        let resource = self
            .sub
            .build_lane_resource(cfg, Arc::clone(&self.runner))
            .map_err(|e| format!("{e:?}"))?;
        Arc::try_unwrap(resource)
            .map_err(|_| "the new lane resource is already shared".to_string())
    }
}
/// Loads the encoder registered as `model` on `sub` on the caller's thread unless it is loaded,
/// and returns the pad token of its model configuration.
fn load_gpu_encoder(sub: &GpuSubengine, model: &ModelId) -> Result<u32, String> {
    let request = |sub: &GpuSubengine| {
        sub.request_model(model, 0, Instant::now())
            .map_err(|e| format!("encoder {model}: {e:?}"))
    };
    match request(sub)? {
        Ready(lease) => lease.release(Instant::now()),
        Started(ticket) => {
            sub.load_model(model, ticket, Instant::now())
                .map_err(|e| format!("encoder {model}: {e:?}"))?
        }
        Loading => {
            return Err(format!("encoder {model} is loading elsewhere"));
        }
        Backoff { .. } => {
            return Err(format!("encoder {model} failed to load recently"));
        }
        Unavailable => return Err(format!("encoder {model} is unavailable")),
    }
    let Ready(lease) = request(sub)? else {
        return Err(format!("encoder {model} is not ready after loading"));
    };
    let pad = lease.handle.encoder.model.config.pad_token_id;
    lease.release(Instant::now());
    u32::try_from(pad)
        .map_err(|_| format!("encoder {model}: pad token {pad} is out of range"))
}
