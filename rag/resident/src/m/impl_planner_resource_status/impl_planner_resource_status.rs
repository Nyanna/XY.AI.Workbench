use crate::g::engine_view::EngineView;
use crate::a::model_id::ModelId;
use crate::k::planner::Planner;
use crate::a::resource_kind::ResourceKind;
use crate::m::impl_planner_resource_status::a::resource_status::ResourceStatus;
use crate::f::subengine::Subengine;
use crate::h::view::View;
use std::iter::Iterator;
use std::option::Option;
use std::vec::Vec;

impl<D, T, E, V> Planner<D, T, E, V> {
    /// Available: a sub-engine offers `kind`. Loaded: a sub-engine of a started planner that
    /// offers it reports it loaded. Never activates or loads anything.
    pub(crate) fn resource_status(
        &self,
        kind: ResourceKind,
        model: Option<&ModelId>,
    ) -> ResourceStatus {
        let view = self.view();
        let offering: Vec<&EngineView> = view
            .engines
            .iter()
            .filter(|e| e.offers.contains(&kind))
            .collect();
        let loaded = view.started
            && offering.iter().any(|e| e.engine.is_loaded(kind, model));
        ResourceStatus {
            available: !offering.is_empty(),
            loaded,
        }
    }
}
