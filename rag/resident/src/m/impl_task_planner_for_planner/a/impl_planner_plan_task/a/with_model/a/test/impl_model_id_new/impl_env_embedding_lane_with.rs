use crate::a::device_handle::DeviceHandle;
#[cfg(test)]
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::env_embedding::EnvEmbedding;
#[cfg(test)]
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::fake_stream_embedding::FakeStreamEmbedding;
use crate::e::lane::Lane;
use crate::b::lane_config::LaneConfig;
use crate::a::lane_kind::LaneKind;
use std::boxed::Box;
use std::clone::Clone;
use std::option::Option::Some;

impl EnvEmbedding {
    pub(crate) fn lane_with(&self, fail_record: bool) -> Lane {
        Lane::new(
            LaneConfig::preset(LaneKind::Query, DeviceHandle::Gpu(0)),
            Some(
                Box::new(FakeStreamEmbedding {
                    ready: self.ready.clone(),
                    syncs: self.syncs.clone(),
                    fail_record,
                    log: self.log.clone(),
                }),
            ),
        )
    }
}
