use crate::c::impl_cpu_config_new::a::impl_measure_config_new::a::default_chunk_budget_ns::DEFAULT_CHUNK_BUDGET_NS;
use crate::a::default_top_k::DEFAULT_TOP_K;
use crate::c::impl_cpu_config_new::a::impl_measure_config_new::a::default_window_ns::DEFAULT_WINDOW_NS;
use crate::a::measure_config::MeasureConfig;

impl MeasureConfig {
    pub(crate) fn new(max_deviation: f64) -> Self {
        MeasureConfig {
            window_ns: DEFAULT_WINDOW_NS,
            chunk_budget_ns: DEFAULT_CHUNK_BUDGET_NS,
            max_deviation,
            top_k: DEFAULT_TOP_K,
        }
    }
}
