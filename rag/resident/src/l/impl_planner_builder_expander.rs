use crate::i::expander::Expander;
use crate::k::planner_builder::PlannerBuilder;
use crate::a::task_kind_tag::TaskKindTag;
use std::string::ToString;
use std::sync::Arc;

impl<D, T, E, V> PlannerBuilder<D, T, E, V> {
    pub(crate) fn expander(
        mut self,
        model_id: &str,
        kind: TaskKindTag,
        e: Arc<dyn Expander>,
    ) -> Self {
        self.expanders.insert((model_id.to_string(), kind), e);
        self
    }
}
