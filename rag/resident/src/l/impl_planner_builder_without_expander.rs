use crate::k::planner_builder::PlannerBuilder;
use crate::a::task_kind_tag::TaskKindTag;
use std::string::ToString;

impl<D, T, E, V> PlannerBuilder<D, T, E, V> {
    pub(crate) fn without_expander(mut self, model_id: &str, kind: TaskKindTag) -> Self {
        self.expanders.remove(&(model_id.to_string(), kind));
        self
    }
}
