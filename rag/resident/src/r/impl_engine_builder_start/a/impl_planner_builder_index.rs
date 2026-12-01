use crate::a::index_id::IndexId;
use crate::k::planner_builder::PlannerBuilder;
use crate::a::push_unique::push_unique;

impl<D, T, E, V> PlannerBuilder<D, T, E, V> {
    pub(crate) fn index(mut self, id: IndexId) -> Self {
        push_unique(&mut self.indexes, id);
        self
    }
}
