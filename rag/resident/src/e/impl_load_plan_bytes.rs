use crate::d::load_plan::LoadPlan;

impl LoadPlan {
    pub(crate) fn bytes(&self) -> u64 {
        match self {
            LoadPlan::Segments { bytes, .. }
            | LoadPlan::Gather { bytes, .. }
            | LoadPlan::DirectMap { bytes, .. } => *bytes,
        }
    }
}

#[cfg(test)]
#[path = "test/impl_load_plan_bytes.rs"]
mod tests;
