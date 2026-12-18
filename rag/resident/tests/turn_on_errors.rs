use xy_ai_resident::DeviceSelection::CpuOnly;
use xy_ai_resident::ResidentError::Model;
#[path = "turn_on_support/test_tree.rs"]
mod test_tree;
use std::io::ErrorKind;
use xy_ai_resident::{DeviceSelection, Precision, Resident, ResidentError};
use test_tree::{config, watchdog, write};
use xy_ai_resident::TaskOptions;
#[test]
fn missing_model_returns_model_error() {
    watchdog(|scratch| {
        let mut config = config(&scratch.join("index"), CpuOnly);
        let missing = scratch.join("missing-model");
        config.model_dir = missing.clone();
        match Resident::open(config) {
            Err(Model(message)) => {
                assert!(message.contains(missing.to_str().unwrap()), "{message}");
            }
            Err(other) => panic!("expected a model error, got {other:?}"),
            Ok(_) => panic!("opening a missing model must fail"),
        }
    });
}
#[test]
fn invalid_inputs_return_errors_and_zero_top_k_does_no_work() {
    watchdog(|scratch| {
        let resident = Resident::open(config(&scratch.join("index"), CpuOnly)).unwrap();
        let root = scratch.join("sources");
        write(&root, "readme.txt", "Sourdough bread is baked in a hot oven.\n");
        assert_eq!(
            resident.index_tree("docs", & root, TaskOptions::default()).unwrap()
            .files_indexed, 1
        );
        let before = resident.stats();
        let missing = scratch.join("missing-root");
        let result = resident.index_tree("docs", &missing, TaskOptions::default());
        assert!(
            matches!(& result, Err(ResidentError::Io { path, source }) if path == &
            missing && source.kind() == ErrorKind::NotFound), "{result:?}"
        );
        let search = |index, query, k| {
            resident.search(index, query, k, TaskOptions::default())
        };
        let unknown = search("unknown", "sourdough bread", 3);
        assert!(
            matches!(& unknown, Err(ResidentError::Config(message)) if message
            .contains("unknown")), "{unknown:?}"
        );
        for query in ["", " \t\n"] {
            let empty = search("docs", query, 3);
            assert!(
                matches!(& empty, Err(ResidentError::Config(message)) if message
                .contains("empty")), "{empty:?}"
            );
        }
        assert!(search("docs", "sourdough bread", 0).unwrap().is_empty());
        assert_eq!(resident.stats(), before);
        resident.shutdown().unwrap();
    });
}
