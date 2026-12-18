use std::path::Path;
use xy_ai_resident::{DeviceStats, Precision, Resident, ResidentConfig, SearchHit};
use crate::test_tree::write;
use xy_ai_resident::TaskOptions;
const BREAD: &str = "Sauerteigbrot backen\nMehl, Wasser und Sauerteigstarter mischen. Den Teig gehen lassen und im heißen Ofen backen.\n";
const HTTP: &str = "// Ein TCP-Listener nimmt Verbindungen entgegen.\n// HTTP-Anfrage parsen: Methode, Pfad und Kopfzeilen aus dem Datenstrom lesen.\n";
const TOMATOES: &str = "Tomaten im Garten pflanzen, regelmäßig gießen und mit Stäben stützen.\n";
const BINARY: [u8; 3] = [0, 0xff, 1];
const BLANK: &str = "  \n";
const QUERIES: [(&str, &str, &str); 2] = [
    ("Wie backe ich Sauerteigbrot?", "kueche/brot.md", BREAD),
    ("how to parse an HTTP request", "code/http_server.rs", HTTP),
];
pub(crate) fn fixture(root: &Path, max_file_bytes: u64) {
    write(root, "kueche/brot.md", BREAD);
    write(root, "code/http_server.rs", HTTP);
    write(root, "garten/tomaten.md", TOMATOES);
    write(root, ".git/config", "[core]\n\tbare = false\n");
    write(root, ".git/ignored.md", BREAD);
    write(root, "bin/blob.dat", BINARY);
    write(root, "big.log", vec![b'x'; max_file_bytes as usize + 1]);
    write(root, "blank.txt", BLANK);
}
pub(crate) fn index_and_reopen(
    config: ResidentConfig,
    root: &Path,
    check_stats: impl Fn(&DeviceStats),
) {
    let open = |config: ResidentConfig| {
        let devices = config.devices;
        Resident::open(config)
            .unwrap_or_else(|error| panic!("cannot open {devices:?}: {error}"))
    };
    let resident = open(config.clone());
    let mut snapshots = Vec::new();
    let report = resident
        .index_tree_with_progress(
            "docs",
            root,
            TaskOptions::default(),
            |progress| {
                snapshots.push(progress);
            },
        )
        .expect("index fixture");
    assert_eq!(report.files_indexed, 3, "{report:?}");
    assert!(report.files_skipped >= 3, "{report:?}");
    assert_eq!(report.files_seen, 6, "{report:?}");
    assert_eq!(report.chunks, 3, "{report:?}");
    assert_eq!(report.entries_written, report.chunks, "{report:?}");
    let indexed_bytes = (BREAD.len() + HTTP.len() + TOMATOES.len()) as u64;
    let initial = snapshots.first().unwrap();
    let skipped_bytes = (BINARY.len() + BLANK.len()) as u64;
    assert_eq!(initial.bytes_total, Some(indexed_bytes + skipped_bytes));
    assert_eq!(initial.bytes_processed, 0);
    assert_eq!(initial.files_total, Some(report.files_seen));
    assert_eq!(initial.files_prepared, 0);
    assert_eq!(initial.chunks_written, 0);
    let final_progress = snapshots.last().unwrap();
    assert_eq!(final_progress.bytes_total, Some(indexed_bytes));
    assert_eq!(final_progress.bytes_processed, indexed_bytes);
    assert!(
        snapshots.windows(2).all(| pair | pair[0].bytes_processed <= pair[1]
        .bytes_processed)
    );
    assert_eq!(final_progress.files_prepared, report.files_seen);
    assert_eq!(final_progress.chunks_prepared, report.chunks);
    assert_eq!(final_progress.chunks_written, report.entries_written);
    assert!(snapshots.iter().all(| p | p.chunks_written <= p.chunks_prepared));
    let before = top_hits(&resident, root);
    check_stats(&resident.stats());
    resident.save("docs").expect("save index");
    resident.shutdown().expect("shut down after indexing");
    let mut config = config;
    config.indexes.clear();
    let reopened = open(config);
    let after = top_hits(&reopened, root);
    for (before, after) in before.iter().zip(&after) {
        assert_eq!(before.path, after.path);
        assert!(
            (before.score - after.score).abs() <= 1e-5,
            "{}: score before save {}, after reopen {}", before.path.display(), before
            .score, after.score,
        );
    }
    check_stats(&reopened.stats());
    reopened.shutdown().expect("shut down reopened index");
}
fn top_hits(resident: &Resident, root: &Path) -> [SearchHit; 2] {
    QUERIES
        .map(|(query, relative, text)| {
            let hits = resident
                .search(
                    "docs",
                    query,
                    2,
                    TaskOptions {
                        precision: Precision::MOST_PRECISE,
                    },
                )
                .expect("search fixture");
            assert_eq!(hits.len(), 2, "{query}: {hits:?}");
            assert!(hits[0].score > hits[1].score, "{query}: {hits:?}");
            let best = &hits[0];
            assert_eq!(best.path, root.join(relative), "{query}: {hits:?}");
            assert_eq!(best.line_range, 1..3, "{query}");
            assert_eq!(best.byte_range, 0..text.len() as u64, "{query}");
            assert_eq!(best.snippet, text, "{query}");
            assert!(! best.stale, "{query}: {best:?}");
            best.clone()
        })
}
