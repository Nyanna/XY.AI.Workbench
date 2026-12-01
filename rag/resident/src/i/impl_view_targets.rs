use crate::g::engine_view::EngineView;
use crate::a::queue_kind::QueueKind;
use crate::a::resource_kind::ResourceKind;
use crate::h::view::View;
use std::iter::Iterator;

impl View {
    pub(crate) fn targets(
        &self,
        queue: QueueKind,
        kind: ResourceKind,
    ) -> impl Iterator<Item = &EngineView> {
        self.engines
            .iter()
            .filter(move |e| e.queues.contains(&queue) && e.offers.contains(&kind))
    }
}
