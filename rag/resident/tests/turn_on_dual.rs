#[path = "turn_on_support/score_comparison.rs"]
mod score_comparison;
#[path = "turn_on_support/test_tree.rs"]
mod test_tree;

use std::path::Path;
use xy_ai_rag::{DeviceSelection, Precision, Resident, ResidentConfig, SearchHit};

use score_comparison::assert_same_rank_one;
use test_tree::{config, watchdog, write};

const SAMPLES: [(&str, &str, &str); 3] = [
    (
        "kueche/brot.md",
        "Sauerteigbrot backen: Mehl, Wasser und Starter mischen und den Teig im Ofen backen.\n",
        "Wie backe ich Sauerteigbrot?",
    ),
    (
        "code/http_server.rs",
        "// HTTP-Anfrage parsen: Methode, Pfad und Kopfzeilen vom TCP-Listener lesen.\n",
        "how to parse an HTTP request",
    ),
    (
        "notes/gpu.txt",
        "CUDA streams schedule GPU kernels and asynchronous memory transfers.\n",
        "Wie plant CUDA Streams und GPU-Kernel?",
    ),
];
const DISTRACTORS: [&str; 4] = [
    "Tomaten im Garten pflanzen, gießen und mit Stäben stützen.",
    "Glassblowing uses a hollow blowpipe to shape molten glass inside a furnace.",
    "Zugvögel ziehen im Herbst in wärmere Regionen und kehren im Frühjahr zurück.",
    "Ocean tides are driven by the gravitational pull of the moon and the sun.",
];
const FILES: usize = 200;

#[test]
fn dual_indexes_the_full_corpus_and_matches_cpu() {
    watchdog(|scratch| {
        let root = scratch.join("sources");
        for (path, text, _) in SAMPLES {
            write(&root, path, text);
        }
        for id in SAMPLES.len()..FILES {
            let topic = DISTRACTORS[id % DISTRACTORS.len()];
            write(
                &root,
                &format!("collection/{id:03}.txt"),
                format!("{topic}\nArchive record {id}.\n"),
            );
        }
        let dual_hits = run(config(&scratch.join("dual-index"), DeviceSelection::Dual), &root);
        let cpu_hits = run(config(&scratch.join("cpu-index"), DeviceSelection::CpuOnly), &root);
        for (dual, cpu) in dual_hits.iter().zip(&cpu_hits) {
            assert_same_rank_one(dual, cpu);
        }
    });
}

fn run(config: ResidentConfig, root: &Path) -> [SearchHit; SAMPLES.len()] {
    let devices = config.devices;
    let resident = Resident::open(config)
        .unwrap_or_else(|error| panic!("cannot open {devices:?}: {error}"));
    let report = resident.index_tree("docs", root).expect("index generated corpus");
    let diagnostic = || resident.stats();
    assert_eq!(report.files_seen, FILES, "{devices:?}: {report:?}\n{:?}", diagnostic());
    assert_eq!(report.files_indexed, FILES, "{devices:?}: {report:?}\n{:?}", diagnostic());
    assert_eq!(report.files_skipped, 0, "{devices:?}: {report:?}\n{:?}", diagnostic());
    assert_eq!(report.chunks, FILES, "{devices:?}: {report:?}\n{:?}", diagnostic());
    assert_eq!(report.entries_written, FILES, "{devices:?}: {report:?}\n{:?}", diagnostic());
    let hits = SAMPLES.map(|(path, _, query)| {
        let hits = resident.search("docs", query, 3, Precision::MOST_PRECISE)
            .unwrap_or_else(|error| panic!("{devices:?}: {query}: {error}\n{:?}", diagnostic()));
        assert_eq!(hits.len(), 3, "{devices:?}: {query}: {hits:?}\n{:?}", diagnostic());
        assert_eq!(hits[0].path, root.join(path), "{devices:?}: {query}: {hits:?}\n{:?}", diagnostic());
        hits[0].clone()
    });
    resident.shutdown().expect("shut down after searching");
    hits
}
