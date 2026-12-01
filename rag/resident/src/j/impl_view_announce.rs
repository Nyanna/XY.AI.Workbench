use crate::g::engine_view::EngineView;
use crate::a::queue_kind::QueueKind;
use crate::a::resource_kind::ResourceKind;
use crate::e::resource_requirements::ResourceRequirements;
use crate::f::subengine::Subengine;
use crate::h::view::View;
use std::clone::Clone;
use std::cmp::PartialEq;
use std::iter::Iterator;
use std::string::String;
use std::sync::Arc;
use std::vec::Vec;

impl View {
    /// Announces every placed resource to its target sub-engines; returns those sub-engines
    /// without duplicates, in order of first appearance.
    pub(crate) fn announce<'a>(
        &self,
        placed: impl Iterator<Item = (QueueKind, &'a ResourceRequirements)>,
    ) -> Vec<(String, Arc<dyn Subengine>)> {
        let mut targets: Vec<(String, Arc<dyn Subengine>)> = Vec::new();
        for (queue, resource) in placed {
            for engine in self.targets(queue, resource.kind()) {
                engine.engine.announce(resource);
                if !targets.iter().any(|(name, _)| *name == engine.name) {
                    targets.push((engine.name.clone(), engine.engine.clone()));
                }
            }
        }
        targets
    }
}
