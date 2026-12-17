use std::fs::write as write_file;
use xy_ai_rag::DeviceSelection::CpuOnly;
use xy_ai_rag::OpClass::Embedding;
use xy_ai_rag::OpClass::Similarity;
use xy_ai_rag::OpClass::Tokenization;
#[path = "turn_on_support/search_fixture.rs"]
mod search_fixture;
#[path = "turn_on_support/test_tree.rs"]
mod test_tree;
use xy_ai_rag::{DeviceClass, DeviceSelection, OpClass, Precision, Resident};
use search_fixture::{fixture, index_and_reopen};
use test_tree::{config, watchdog, write};
use xy_ai_rag::TaskOptions;
#[test]
fn cpu_indexes_searches_and_reopens() {
    watchdog(|scratch| {
        let root = scratch.join("sources");
        let mut config = config(&scratch.join("index"), CpuOnly);
        config.filter.extensions.clear();
        fixture(&root, config.filter.max_file_bytes);
        index_and_reopen(
            config,
            &root,
            |stats| {
                for op in [Tokenization, Embedding, Similarity] {
                    assert!(
                        stats.ops.iter().any(|& (device, class, count) | { device ==
                        DeviceClass::Cpu && class == op && count > 0 }),
                        "no CPU {op:?}: {stats:?}"
                    );
                }
                assert!(
                    stats.ops.iter().all(|& (device, _, count) | { device ==
                    DeviceClass::Cpu || count == 0 }),
                    "non-CPU operations in CPU-only mode: {stats:?}"
                );
            },
        );
    });
}
#[test]
fn changed_source_has_no_snippet_after_reopen() {
    watchdog(|scratch| {
        let root = scratch.join("sources");
        let text = "Rust is a systems programming language.\nIts ownership model ensures memory safety without garbage collection.\n";
        let source = write(&root, "nested/rust.txt", text);
        write(
            &root,
            "cats.txt",
            "Cats enjoy chasing toys and sleeping in sunny rooms.\n",
        );
        let config = config(&scratch.join("index"), CpuOnly);
        let resident = Resident::open(config.clone()).unwrap();
        assert_eq!(
            resident.index_tree("docs", & root, TaskOptions::default()).unwrap()
            .entries_written, 2
        );
        let query = "Which programming language guarantees memory safety with ownership?";
        let search = |resident: &Resident, k| {
            resident
                .search(
                    "docs",
                    query,
                    k,
                    TaskOptions {
                        precision: Precision::MOST_PRECISE,
                    },
                )
                .unwrap()
        };
        let hits = search(&resident, 2);
        assert_eq!(hits.len(), 2);
        assert!(hits[0].score > hits[1].score);
        assert_eq!(hits[0].path, source);
        assert_eq!(hits[0].byte_range, 0..text.len() as u64);
        assert_eq!(hits[0].line_range, 1..3);
        assert_eq!(hits[0].snippet, text);
        assert!(! hits[0].stale);
        assert_eq!(resident.discarded_search_hits(), 0);
        resident.save("docs").unwrap();
        drop(resident);
        let reopened = Resident::open(config).unwrap();
        assert_eq!(search(& reopened, 2), hits);
        write_file(&source, "The indexed text has been replaced.\n").unwrap();
        let changed = search(&reopened, 1);
        assert_eq!(changed.len(), 1);
        assert_eq!(changed[0].path, source);
        assert!(changed[0].stale);
        assert!(changed[0].snippet.is_empty());
        reopened.shutdown().unwrap();
    });
}
