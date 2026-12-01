#[cfg(test)]
use crate::r::impl_engine_builder_workers::tests::log_engine::LogEngine;
#[cfg(test)]
use crate::r::impl_engine_builder_workers::tests::probe::Probe;
use crate::a::queue_kind::QueueKind;
use crate::a::resource_kind::ResourceKind;
use std::sync::Arc;

pub(crate) fn trioEngine(log: &LogEngine) -> [Arc<Probe>; 3] {
    use ResourceKind::*;
    [
        Arc::new(
            Probe::new(
                "cpu",
                QueueKind::Cpu,
                &[Tokenizer, Encoder, Index, Scorer, CrossEncoder],
                log,
            ),
        ),
        Arc::new(
            Probe::new("gpu", QueueKind::Gpu, &[Encoder, Scorer, CrossEncoder], log),
        ),
        Arc::new(
            Probe::new(
                "shared",
                QueueKind::Shared,
                &[Encoder, Index, Scorer, CrossEncoder],
                log,
            ),
        ),
    ]
}
