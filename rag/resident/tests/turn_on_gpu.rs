use xy_ai_rag::DeviceSelection::GpuOnly;
use xy_ai_rag::OpClass::Embedding;
use xy_ai_rag::OpClass::L2Normalization;
use xy_ai_rag::OpClass::Pooling;
use xy_ai_rag::OpClass::Similarity;

#[path = "turn_on_support/test_tree.rs"]
mod test_tree;

use xy_ai_rag::{DeviceClass, DeviceSelection, DeviceStats, OpClass, Precision, Resident};

use test_tree::{config, watchdog, write};

#[test]
fn gpu_indexes_and_searches_without_cpu_fallback() {
    watchdog(|scratch| {
        let root = scratch.join("sources");
        write(
            &root,
            "bread.md",
            "Sauerteigbrot backen: Mehl, Wasser und Starter mischen.\n",
        );
        write(
            &root,
            "tomatoes.md",
            "Tomaten im Garten pflanzen und gießen.\n",
        );

        let config = config(&scratch.join("index"), GpuOnly);
        let resident = Resident::open(config).expect("open GPU resident");
        let report = resident
            .index_tree("docs", &root)
            .expect("index GPU corpus");
        assert_eq!(report.files_indexed, 2, "{report:?}");
        assert_eq!(report.entries_written, 2, "{report:?}");

        let hits = resident
            .search(
                "docs",
                "How do I bake sourdough bread?",
                2,
                Precision::MOST_PRECISE,
            )
            .expect("search GPU index");
        assert_eq!(hits.len(), 2, "{hits:?}");
        assert_eq!(hits[0].path, root.join("bread.md"), "{hits:?}");
        assert!(hits[0].score > hits[1].score, "{hits:?}");
        assert_gpu_stats(&resident.stats());
        resident.shutdown().expect("shut down GPU resident");
    });
}

fn assert_gpu_stats(stats: &DeviceStats) {
    let count = |device, op| {
        stats
            .ops
            .iter()
            .filter(|&&(d, class, _)| d == device && class == op)
            .map(|&(_, _, count)| count)
            .sum::<u64>()
    };
    for op in [
        Embedding,
        Pooling,
        L2Normalization,
        Similarity,
    ] {
        assert!(
            count(DeviceClass::Gpu(0), op) > 0,
            "no GPU(0) {op:?}: {stats:?}"
        );
        assert_eq!(
            count(DeviceClass::Cpu, op),
            0,
            "unexpected CPU {op:?}: {stats:?}"
        );
    }
    assert!(
        count(DeviceClass::Cpu, OpClass::Tokenization) > 0,
        "{stats:?}"
    );
}
