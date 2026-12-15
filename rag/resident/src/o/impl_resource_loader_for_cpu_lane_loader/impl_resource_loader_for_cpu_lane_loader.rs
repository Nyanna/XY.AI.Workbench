use crate::a::batch_limit::BatchLimit;
use crate::k::cpu_context::CpuContext;
use crate::c::cpu_error::CpuError;
use crate::n::cpu_lane_loader::CpuLaneLoader;
use crate::h::cpu_lane_resource::CpuLaneResource;
use crate::j::cpu_subengine::CpuSubengine;
use crate::a::device_handle::DeviceHandle;
use crate::l::engine_step::EngineStep;
use crate::g::gpu_completion::GpuCompletion;
use crate::e::lane::Lane;
use crate::b::lane_config::LaneConfig;
use crate::a::lane_kind::LaneKind;
use crate::h::lane_resource_config::LaneResourceConfig;
use crate::d::lease_resource::LeaseResource;
use crate::c::loaded_tokenizer::LoadedTokenizer;
use crate::a::model_id::ModelId;
use crate::h::op_meta::OpMeta;
use crate::d::queue::Queue;
use crate::m::resident_step::ResidentStep;
use crate::c::resident_task::ResidentTask;
use crate::b::resident_task_error::ResidentTaskError;
use crate::a::resource_kind::ResourceKind;
use crate::a::resource_loader::ResourceLoader;
use crate::b::subengine_notifier::SubengineNotifier;
use std::clone::Clone;
use std::option::Option::None;
use std::option::Option::Some;
use std::result::Result;
use std::string::String;
use std::string::ToString;
use std::sync::Arc;
use std::time::Instant;
use crate::a::batch_limit::BatchLimit::Tokens;
use crate::a::device_handle::DeviceHandle::CpuHandle;
use crate::a::lane_kind::LaneKind::Query;
impl ResourceLoader<CpuLaneResource<OpMeta, ResidentStep>> for CpuLaneLoader {
    fn load(&self) -> Result<CpuLaneResource<OpMeta, ResidentStep>, String> {
        self.runner.activate()?;
        let mut limit = self.limit.clone();
        if let (Some(model), Tokens { pad_token_id, .. }) = (
            &self.pad_model,
            &mut limit,
        ) {
            let lane = Lane::new(
                LaneConfig::preset(Query, CpuHandle),
                None,
            );
            let lease = CpuContext::new(&self.sub, &lane)
                .tokenizer(model)
                .map_err(|e| format!("pad token of {model}: {e}"))?;
            *pad_token_id = lease.handle().pad_token_id();
            lease.release(Instant::now());
        }
        let cfg = LaneResourceConfig {
            own: Arc::clone(&self.own),
            shared: self.shared.clone(),
            filter: Arc::clone(&self.filter),
            completion: None,
            limit,
            notifier: self.notifier.clone(),
            kind: self.kind,
            device: CpuHandle,
        };
        let resource = self
            .sub
            .lane_resource(cfg, Arc::clone(&self.runner))
            .map_err(|e| e.to_string())?;
        Arc::try_unwrap(resource)
            .map_err(|_| "the new lane resource is already shared".to_string())
    }
}
