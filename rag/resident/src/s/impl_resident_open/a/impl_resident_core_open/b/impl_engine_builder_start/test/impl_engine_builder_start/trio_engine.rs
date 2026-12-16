use crate::a::queue_kind::QueueKind::Cpu;
use crate::a::queue_kind::QueueKind::Gpu;
use crate::a::queue_kind::QueueKind::Shared;
use crate::a::resource_kind::ResourceKind::CrossEncoder;
use crate::a::resource_kind::ResourceKind::Encoder;
use crate::a::resource_kind::ResourceKind::Index;
use crate::a::resource_kind::ResourceKind::Scorer;
use crate::a::resource_kind::ResourceKind::Tokenizer;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::impl_engine_builder_start::tests::log_engine::LogEngine;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::impl_engine_builder_start::tests::probe::Probe;
use crate::a::resource_kind::ResourceKind;
use std::sync::Arc;

pub(crate) fn trioEngine(log: &LogEngine) -> [Arc<Probe>; 3] {
    [
        Arc::new(
            Probe::new(
                "cpu",
                Cpu,
                &[Tokenizer, Encoder, Index, Scorer, CrossEncoder],
                log,
            ),
        ),
        Arc::new(
            Probe::new("gpu", Gpu, &[Encoder, Scorer, CrossEncoder], log),
        ),
        Arc::new(
            Probe::new(
                "shared",
                Shared,
                &[Encoder, Index, Scorer, CrossEncoder],
                log,
            ),
        ),
    ]
}
