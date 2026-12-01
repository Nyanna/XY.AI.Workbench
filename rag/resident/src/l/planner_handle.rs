use crate::k::planner::Planner;
use std::sync::Arc;

pub(crate) struct PlannerHandle<D, T, E, V>(pub(crate) Arc<Planner<D, T, E, V>>);
