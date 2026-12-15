use xy_ai_rag::DeviceSelection::Dual;

#[path = "turn_on_support/test_tree.rs"]
mod test_tree;

use xy_ai_rag::{DeviceSelection, Precision, Resident};

use test_tree::{config, watchdog, write};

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
        let report = resident.index_tree("docs", &root).expect("index corpus");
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
                Precision::MOST_PRECISE,
            )
            .expect("search dual index");
        assert_eq!(hits.len(), documents.len(), "{hits:?}");
        assert_eq!(hits[0].path, root.join(documents[0].0), "{hits:?}");
        resident.shutdown().expect("shut down dual resident");
    });
}
