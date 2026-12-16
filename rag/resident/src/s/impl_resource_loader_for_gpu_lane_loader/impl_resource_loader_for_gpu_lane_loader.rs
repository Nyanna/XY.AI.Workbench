use crate::f::batch_runner::BatchRunner;
use crate::a::device_handle::DeviceHandle;
use crate::l::engine_step::EngineStep;
use crate::g::gpu_completion::GpuCompletion;
use crate::f::gpu_error::GpuError;
use crate::q::gpu_lane_loader::GpuLaneLoader;
use crate::h::gpu_lane_resource::GpuLaneResource;
use crate::p::gpu_subengine::GpuSubengine;
use crate::h::lane_resource_config::LaneResourceConfig;
use crate::a::model_id::ModelId;
use crate::h::op_meta::OpMeta;
use crate::d::queue::Queue;
use crate::m::resident_step::ResidentStep;
use crate::c::resident_task::ResidentTask;
use crate::b::resident_task_error::ResidentTaskError;
use crate::a::resource_kind::ResourceKind;
use crate::a::resource_loader::ResourceLoader;
use crate::b::subengine_notifier::SubengineNotifier;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::load_gpu_encoder::load_gpu_encoder;
use crate::a::batch_limit::BatchLimit::Tokens;
use std::clone::Clone;
use std::iter::Iterator;
use std::option::Option::Some;
use std::result::Result;
use std::string::String;
use std::string::ToString;
use std::sync::Arc;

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
