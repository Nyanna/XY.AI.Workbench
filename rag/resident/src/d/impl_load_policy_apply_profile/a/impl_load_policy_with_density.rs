use crate::a::load_policy::LoadPolicy;

impl LoadPolicy {
    /// Non-finite values are ignored; finite values are clamped to [0, 1].
    pub(crate) fn with_density(mut self, d: f64) -> Self {
        if d.is_finite() {
            self.density_threshold = d.clamp(0.0, 1.0);
        }
        self
    }
}
