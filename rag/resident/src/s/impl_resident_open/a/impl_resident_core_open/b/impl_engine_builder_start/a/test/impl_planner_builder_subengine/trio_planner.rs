use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_planner_builder_subengine::tests::log_planner::LogPlanner;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_planner_builder_subengine::tests::mock_engine::MockEngine;
use crate::a::queue_kind::QueueKind;
use crate::a::resource_kind::ResourceKind::CrossEncoder;
use crate::a::resource_kind::ResourceKind::Encoder;
use crate::a::resource_kind::ResourceKind::Index;
use crate::a::resource_kind::ResourceKind::Scorer;
use crate::a::resource_kind::ResourceKind::Tokenizer;
use std::sync::Arc;

pub(crate) fn trioPlanner(log: &LogPlanner) -> [Arc<MockEngine>; 3] {
    [
        Arc::new(
            MockEngine::new(
                "cpu",
                QueueKind::Cpu,
                &[Tokenizer, Encoder, Index, Scorer, CrossEncoder],
                log,
            ),
        ),
        Arc::new(
            MockEngine::new(
                "gpu",
                QueueKind::Gpu,
                &[Encoder, Index, Scorer, CrossEncoder],
                log,
            ),
        ),
        Arc::new(
            MockEngine::new(
                "shared",
                QueueKind::Shared,
                &[Encoder, Index, Scorer, CrossEncoder],
                log,
            ),
        ),
    ]
}
