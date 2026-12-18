use xy_ai_resident::DeviceSelection::Dual;
#[path = "turn_on_support/test_tree.rs"]
mod test_tree;
use xy_ai_resident::{DeviceSelection, Precision, Resident};
use test_tree::{config, watchdog, write};
use xy_ai_resident::OpClass::Similarity;
use xy_ai_resident::TaskOptions;
#[test]
fn dual_indexes_and_searches_a_small_corpus() {
    watchdog(|scratch| {
        let root = scratch.join("sources");
        let documents = [
            (
                "code/http_server.rs",
                "// Parse an HTTP request: read its method, path, and headers.\n",
            ),
            (
                "notes/gpu.txt",
                "CUDA streams schedule GPU kernels and asynchronous memory transfers.\n",
            ),
            (
                "garten/tomaten.md",
                "Tomaten im Garten pflanzen, gießen und mit Stäben stützen.\n",
            ),
        ];
        for (path, text) in documents {
            write(&root, path, text);
        }
        let config = config(&scratch.join("index"), Dual);
        let resident = Resident::open(config).expect("open dual resident");
        let report = resident
            .index_tree("docs", &root, TaskOptions::default())
            .expect("index corpus");
        assert_eq!(report.files_seen, documents.len(), "{report:?}");
        assert_eq!(report.files_indexed, documents.len(), "{report:?}");
        assert_eq!(report.files_skipped, 0, "{report:?}");
        assert_eq!(report.chunks, documents.len(), "{report:?}");
        assert_eq!(report.entries_written, documents.len(), "{report:?}");
        let hits = resident
            .search(
                "docs",
                "How do I parse an HTTP request?",
                documents.len(),
                TaskOptions {
                    precision: Precision::MOST_PRECISE,
                },
            )
            .expect("search dual index");
        assert_eq!(hits.len(), documents.len(), "{hits:?}");
        assert_eq!(hits[0].path, root.join(documents[0].0), "{hits:?}");
        let stats = resident.stats();
        let scoring: Vec<_> = stats
            .ops
            .iter()
            .filter(|(_, op, count)| *op == Similarity && *count > 0)
            .collect();
        assert_eq!(scoring.len(), 1, "one device should claim the search: {stats:?}");
        assert_eq!(scoring[0].2, 1, "one similarity operation should run: {stats:?}");
        resident.shutdown().expect("shut down dual resident");
    });
}
