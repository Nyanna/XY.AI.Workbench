use crate::a::embedding_input::EmbeddingInput;
use crate::a::embedding_mode::EmbeddingMode;
use crate::a::index_id::IndexId;
use crate::a::precision::Precision;
use crate::g::task_spec::TaskSpec;
use crate::t::resident_fixtures::e5_model::e5_model;
use crate::t::resident_fixtures::embed_task::embed_task;
use crate::t::resident_fixtures::write_request::write_request;

#[test]
fn embed_maps_texts_mode_and_target_index() {
    for (target, expected_index) in [
        (None, None),
        (Some(write_request(2)), Some(IndexId("docs".into()))),
    ] {
        let TaskSpec::Embedding { task, target_index } = embed_task(&["a", "b"], target).spec()
        else {
            panic!("embed must resolve to an embedding spec");
        };
        assert_eq!(task.input, EmbeddingInput::Many(vec!["a".into(), "b".into()]));
        assert_eq!(task.model, e5_model());
        assert_eq!(task.mode, EmbeddingMode::Passage);
        assert_eq!(task.precision, Precision::F32);
        assert!(task.target.is_none());
        assert_eq!(target_index, expected_index);
    }
}
