use crate::a::batch_limit::BatchLimit;
use crate::a::resource_loader::ResourceLoader;
use crate::h::lane_resource::GpuLaneResource;
use crate::h::lane_resource_config::LaneResourceConfig;
use crate::h::op_meta::OpMeta;
use crate::t::gpu_lane_loader::GpuLaneLoader;
use crate::t::load_gpu_encoder::load_gpu_encoder;
use crate::t::resident_engine_types::ResidentStep;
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
            if let (0, BatchLimit::Tokens { pad_token_id, .. }) = (position, &mut limit) {
                *pad_token_id = pad;
            }
        }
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
        Arc::try_unwrap(resource).map_err(|_| "the new lane resource is already shared".to_string())
    }
}
