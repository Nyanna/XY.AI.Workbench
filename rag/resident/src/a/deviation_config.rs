use std::clone::Clone;

#[derive(Debug, Clone)]
pub(crate) struct DeviationConfig {
    pub(crate) max_deviation: f64,
    pub(crate) top_k: usize,
    pub(crate) ratio_min: f64,
    pub(crate) ratio_max: f64,
}
