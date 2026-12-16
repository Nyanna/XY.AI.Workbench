use crate::a::embedding_input::EmbeddingInput;
use crate::a::embedding_mode::EmbeddingMode;
use crate::d::embedding_task::EmbeddingTask;
use crate::a::index_id::IndexId;
use crate::b::index_write_request::IndexWriteRequest;
use crate::a::model_id::ModelId;
use crate::c::resident_task::ResidentTask;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::e5_model::e5_model;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::embed_task::embed_task;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::write_request::write_request;
use crate::g::task_spec::TaskSpec::Embedding;
use std::convert::Into;
use std::option::Option::None;
use std::option::Option::Some;

#[test]
fn embed_maps_texts_mode_and_target_index() {
    for (target, expected_index) in [
        (None, None),
        (Some(write_request(2)), Some(IndexId("docs".into()))),
    ] {
        let Embedding { task, target_index } = embed_task(&["a", "b"], target)
            .spec() else {
            panic!("embed must resolve to an embedding spec");
        };
        assert_eq!(task.input, EmbeddingInput::Many(vec!["a".into(), "b".into()]));
        assert_eq!(task.model, e5_model());
        assert_eq!(task.mode, EmbeddingMode::Passage);
        assert!(task.target.is_none());
        assert_eq!(target_index, expected_index);
    }
}
