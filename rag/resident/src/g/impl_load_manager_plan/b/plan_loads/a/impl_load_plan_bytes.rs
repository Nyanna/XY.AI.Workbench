use crate::d::load_plan::LoadPlan;

impl LoadPlan {
    pub(crate) fn bytes(&self) -> u64 {
        match self {
            Segments { bytes, .. }
            | Gather { bytes, .. }
            | DirectMap { bytes, .. } => *bytes,
        }
    }
}

#[cfg(test)]
#[path = "test/impl_load_plan_bytes.rs"]
mod tests;
