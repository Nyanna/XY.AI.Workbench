use crate::g::impl_cpu_measurer_new::a::cpu_docs::CPU_DOCS;
use crate::c::impl_cpu_config_new::a::impl_measure_config_new::a::default_chunk_budget_ns::DEFAULT_CHUNK_BUDGET_NS;
use crate::c::impl_cpu_config_new::a::impl_measure_config_new::a::default_window_ns::DEFAULT_WINDOW_NS;
use crate::k::impl_measure_for_gpu_measurer::b::impl_gpu_measurer_flush::a::gpu_flush_bytes::GPU_FLUSH_BYTES;
use crate::k::impl_measure_for_gpu_measurer::d::impl_gpu_measurer_warm_up::a::gpu_warmup_ns::GPU_WARMUP_NS;
use crate::a::max_reps::MAX_REPS;
use crate::k::impl_measure_for_gpu_measurer::d::impl_gpu_measurer_plan::a::impl_plan_from_pass::a::min_reps::MIN_REPS;
use crate::a::measure_config::MeasureConfig;
use crate::f::impl_measurement_result_from_samples::a::stable_max_spread::STABLE_MAX_SPREAD;

#[test]
fn defaults_follow_the_constants() {
    let cfg = MeasureConfig::new(0.2);
    assert_eq!(cfg.window_ns, DEFAULT_WINDOW_NS);
    assert_eq!(cfg.chunk_budget_ns, DEFAULT_CHUNK_BUDGET_NS);
    assert_eq!(cfg.max_deviation, 0.2);
    assert_eq!(cfg.top_k, 5);
    assert_eq!(DEFAULT_WINDOW_NS, 10_000_000);
    assert_eq!(DEFAULT_CHUNK_BUDGET_NS, 5_000_000);
    assert_eq!(CPU_DOCS, 4_000);
    assert_eq!(GPU_FLUSH_BYTES, 64 * 1024 * 1024);
    assert_eq!(GPU_WARMUP_NS, 100_000_000);
    assert_eq!((MIN_REPS, MAX_REPS), (1, 10_000));
    assert_eq!(STABLE_MAX_SPREAD, 0.05);
}
