#[path = "turn_on_support/score_comparison.rs"]
mod score_comparison;
#[path = "turn_on_support/search_fixture.rs"]
mod search_fixture;
#[path = "turn_on_support/test_tree.rs"]
mod test_tree;

use xy_ai_rag::{DeviceClass, DeviceSelection, DeviceStats, OpClass};

use score_comparison::assert_same_rank_one;
use search_fixture::{fixture, index_and_reopen};
use test_tree::{config, watchdog};

#[test]
fn gpu_indexes_searches_and_reopens_like_cpu() {
    watchdog(|scratch| {
        let root = scratch.join("sources");
        let mut gpu = config(&scratch.join("gpu-index"), DeviceSelection::GpuOnly);
        gpu.filter.extensions.clear();
        let mut cpu = gpu.clone();
        cpu.devices = DeviceSelection::CpuOnly;
        cpu.index_dir = scratch.join("cpu-index");
        fixture(&root, gpu.filter.max_file_bytes);

        let gpu_hits = index_and_reopen(gpu, &root, assert_gpu_stats);
        let cpu_hits = index_and_reopen(cpu, &root, |_| {});
        for (gpu_hit, cpu_hit) in gpu_hits.iter().zip(&cpu_hits) {
            assert_same_rank_one(gpu_hit, cpu_hit);
        }
    });
}

fn assert_gpu_stats(stats: &DeviceStats) {
    let count = |device, op| {
        stats.ops.iter()
            .filter(|&&(d, class, _)| d == device && class == op)
            .map(|&(_, _, count)| count)
            .sum::<u64>()
    };
    for op in [OpClass::Embedding, OpClass::Pooling, OpClass::L2Normalization, OpClass::Similarity] {
        assert!(count(DeviceClass::Gpu(0), op) > 0, "no GPU(0) {op:?}: {stats:?}");
        assert_eq!(count(DeviceClass::Cpu, op), 0, "unexpected CPU {op:?}: {stats:?}");
    }
    assert!(count(DeviceClass::Cpu, OpClass::Tokenization) > 0, "{stats:?}");
}
