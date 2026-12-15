use crate::d::load_plan::LoadPlan;

impl LoadPlan {
    pub(crate) fn kind(&self) -> &'static str {
        match self {
            Segments { .. } => "segments",
            Gather { .. } => "gather",
            DirectMap { .. } => "direct-map",
        }
    }
}
