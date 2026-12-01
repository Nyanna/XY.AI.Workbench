use crate::a::load_policy::LoadPolicy;

impl LoadPolicy {
    pub(crate) fn density_threshold(&self) -> f64 {
        self.density_threshold
    }
}

#[cfg(test)]
#[path = "test/impl_load_policy_density_threshold.rs"]
mod tests;
