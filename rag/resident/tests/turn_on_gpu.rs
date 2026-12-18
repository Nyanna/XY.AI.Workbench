use xy_ai_resident::DeviceSelection::GpuOnly;
use xy_ai_resident::OpClass::Embedding;
use xy_ai_resident::OpClass::L2Normalization;
use xy_ai_resident::OpClass::Pooling;
use xy_ai_resident::OpClass::Similarity;
#[path = "turn_on_support/test_tree.rs"]
mod test_tree;
use xy_ai_resident::{
    DeviceClass, DeviceSelection, DeviceStats, OpClass, Precision, Resident,
};
use test_tree::{config, watchdog, write};
use std::env::{current_exe, var_os};
use std::fs::{metadata, read, read_dir};
use std::path::PathBuf;
use std::process::Command;
use xy_ai_resident::TaskOptions;
#[test]
fn gpu_indexes_and_searches_without_cpu_fallback() {
    const CACHE_ENV: &str = "RESIDENT_TEST_GPU_CACHE";
    let Some(cache) = var_os(CACHE_ENV) else {
        watchdog(|scratch| {
            let cache = scratch.join("cache");
            let status = Command::new(current_exe().unwrap())
                .args(["--exact", "gpu_indexes_and_searches_without_cpu_fallback"])
                .env(CACHE_ENV, &cache)
                .env("XDG_CACHE_HOME", &cache)
                .status()
                .unwrap();
            assert!(status.success(), "isolated GPU test failed: {status}");
        });
        return;
    };
    let cache = PathBuf::from(cache).join("xy-ai-resident");
    let records = cache.join("gpu-dense");
    let encoder_records = cache.join("gpu-encoder");
    watchdog(move |scratch| {
        let root = scratch.join("sources");
        write(
            &root,
            "bread.md",
            "Sauerteigbrot backen: Mehl, Wasser und Starter mischen.\n",
        );
        write(&root, "tomatoes.md", "Tomaten im Garten pflanzen und gießen.\n");
        let config = config(&scratch.join("index"), GpuOnly);
        let resident = Resident::open(config.clone()).expect("open GPU resident");
        assert!(! encoder_records.exists(), "encoder measured during open");
        let report = resident
            .index_tree(
                "docs",
                &root,
                TaskOptions {
                    precision: Precision::new(73),
                },
            )
            .expect("index GPU corpus");
        assert_eq!(report.files_indexed, 2, "{report:?}");
        assert_eq!(report.entries_written, 2, "{report:?}");
        assert!(! records.exists(), "scorer measured before first use");
        let query = "How do I bake sourdough bread?";
        let hits = resident
            .search("docs", query, 2, TaskOptions::default())
            .expect("search GPU index");
        assert_eq!(hits.len(), 2, "{hits:?}");
        assert_eq!(hits[0].path, root.join("bread.md"), "{hits:?}");
        assert!(hits[0].score > hits[1].score, "{hits:?}");
        assert_gpu_stats(&resident.stats());
        let files = read_dir(&records).unwrap().collect::<Result<Vec<_>, _>>().unwrap();
        assert_eq!(files.len(), 1, "one device should save one record");
        let record = files[0].path();
        let cached = read(&record).unwrap();
        let written_at = metadata(&record).unwrap().modified().unwrap();
        let encoder_files = read_dir(&encoder_records)
            .unwrap()
            .collect::<Result<Vec<_>, _>>()
            .unwrap();
        assert_eq!(encoder_files.len(), 1, "one device should save one encoder record");
        let encoder_record = encoder_files[0].path();
        let encoder_cached = read(&encoder_record).unwrap();
        let encoder_written_at = metadata(&encoder_record).unwrap().modified().unwrap();
        resident.save("docs").expect("save GPU index");
        resident.shutdown().expect("shut down GPU resident");
        let reopened = Resident::open(config).expect("reopen GPU resident");
        let precise = reopened
            .search("docs", query, 2, TaskOptions::default())
            .expect("reuse GPU calibration");
        assert_eq!(precise.len(), hits.len());
        for (cold, warm) in hits.iter().zip(&precise) {
            assert_eq!(cold.path, warm.path);
            assert!((cold.score - warm.score).abs() <= 1e-5, "{cold:?} vs {warm:?}");
        }
        assert_eq!(read(& record).unwrap(), cached);
        assert_eq!(metadata(& record).unwrap().modified().unwrap(), written_at);
        assert_eq!(read(& encoder_record).unwrap(), encoder_cached);
        assert_eq!(
            metadata(& encoder_record).unwrap().modified().unwrap(), encoder_written_at
        );
        assert_gpu_stats(&reopened.stats());
        reopened.shutdown().expect("shut down reopened GPU resident");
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
    for op in [Embedding, Pooling, L2Normalization, Similarity] {
        assert!(count(DeviceClass::Gpu(0), op) > 0, "no GPU(0) {op:?}: {stats:?}");
        assert_eq!(count(DeviceClass::Cpu, op), 0, "unexpected CPU {op:?}: {stats:?}");
    }
    assert!(count(DeviceClass::Cpu, OpClass::Tokenization) > 0, "{stats:?}");
}
