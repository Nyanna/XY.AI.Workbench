use crate::d::load_plan::LoadPlan;

impl LoadPlan {
    pub(crate) fn kind(&self) -> &'static str {
        match self {
            LoadPlan::Segments { .. } => "segments",
            LoadPlan::Gather { .. } => "gather",
            LoadPlan::DirectMap { .. } => "direct-map",
        }
    }
}
