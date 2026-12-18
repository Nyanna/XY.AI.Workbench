use std::fs::write as write_file;
use xy_ai_resident::DeviceSelection::CpuOnly;
use xy_ai_resident::OpClass::Embedding;
use xy_ai_resident::OpClass::Similarity;
use xy_ai_resident::OpClass::Tokenization;
#[path = "turn_on_support/search_fixture.rs"]
mod search_fixture;
#[path = "turn_on_support/test_tree.rs"]
mod test_tree;
use xy_ai_resident::{DeviceClass, DeviceSelection, OpClass, Precision, Resident};
use search_fixture::{fixture, index_and_reopen};
use test_tree::{config, watchdog, write};
use xy_ai_resident::TaskOptions;
use std::process::Command;
use std::fs::create_dir;
use std::path::Path;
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
fn index_progress_counts_overlapping_chunks_once() {
    watchdog(|scratch| {
        let root = scratch.join("sources");
        let text = "The index stores multilingual text. ".repeat(12);
        write(&root, "document.txt", &text);
        let mut config = config(&scratch.join("index"), CpuOnly);
        config.chunking.max_tokens = 24;
        config.chunking.overlap_tokens = 6;
        let resident = Resident::open(config).unwrap();
        let mut snapshots = Vec::new();
        let report = resident
            .index_tree_with_progress(
                "docs",
                &root,
                TaskOptions::default(),
                |progress| {
                    snapshots.push(progress);
                },
            )
            .unwrap();
        assert!(report.entries_written > 1, "{report:?}");
        let bytes = text.len() as u64;
        assert_eq!(snapshots.last().unwrap().bytes_processed, bytes);
        assert!(
            snapshots.iter().any(| progress | { progress.chunks_written > 0 && (1..bytes)
            .contains(& progress.bytes_processed) })
        );
        resident.shutdown().unwrap();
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
        write_file(&source, "The indexed text has been replaced.\n").unwrap();
        let changed = search(&reopened, 1);
        assert_eq!(changed.len(), 1);
        assert_eq!(changed[0].path, source);
        assert!(changed[0].stale);
        assert!(changed[0].snippet.is_empty());
        reopened.shutdown().unwrap();
    });
}
#[test]
fn cli_creates_a_searchable_index_for_an_empty_tree() {
    watchdog(|scratch| {
        create_dir(scratch.join("empty")).unwrap();
        run_cli(scratch, &["index", "output/empty.parquet", "empty"]);
        assert!(scratch.join("output/empty.parquet").is_file());
        let results = run_cli(scratch, &["search", "output/empty", "anything"]);
        assert!(! results.lines().any(| line | line.starts_with("1\t")), "{results}");
    });
}
fn run_cli(cwd: &Path, args: &[&str]) -> String {
    let output = Command::new(env!("CARGO_BIN_EXE_resident"))
        .current_dir(cwd)
        .args(args)
        .args(["--devices", "cpu"])
        .output()
        .expect("run resident CLI");
    assert!(
        output.status.success(), "resident {args:?} failed: {}\n{}\n{}", output.status,
        String::from_utf8_lossy(& output.stdout), String::from_utf8_lossy(& output
        .stderr),
    );
    String::from_utf8(output.stdout).expect("UTF-8 CLI output")
}
#[test]
fn cli_indexes_and_searches_from_another_working_directory() {
    watchdog(|scratch| {
        let root = scratch.join("sources");
        let text = "Rust uses ownership to guarantee memory safety.";
        write(&root, "rust.md", format!("{text}\n"));
        write(&root, ".gitignore", "rust.md\n");
        write(&root, ".git/hidden.md", "Private repository metadata.\n");
        let index_file = scratch.join("output/index/docs.parquet");
        assert!(! scratch.join("output").exists());
        run_cli(scratch, &["index", "output/index/docs", "sources"]);
        assert!(index_file.is_file());
        let results = run_cli(
            scratch,
            &["search", index_file.to_str().unwrap(), "Which language uses ownership?"],
        );
        assert!(results.contains("rust.md:1-2"), "{results}");
        assert!(results.contains(text), "{results}");
        assert!(! results.contains("hidden.md"), "{results}");
    });
}
