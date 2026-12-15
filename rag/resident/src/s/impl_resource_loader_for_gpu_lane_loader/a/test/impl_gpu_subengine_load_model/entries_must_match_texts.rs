use crate::b::index_write_request::IndexWriteRequest;
use crate::c::resident_task::ResidentTask;
use crate::b::resident_task_error::ResidentTaskError;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::impl_gpu_subengine_load_model::tests::embed_task::embed_task;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::impl_gpu_subengine_load_model::tests::write_request::write_request;
use std::option::Option::None;
use std::option::Option::Some;
use std::result::Result::Ok;
use crate::b::resident_task_error::ResidentTaskError::Contract;

#[test]
fn entries_must_match_texts() {
    assert_eq!(embed_task(&["a", "b"], None).validate(), Ok(()));
    assert_eq!(embed_task(&["a", "b"], Some(write_request(2))).validate(), Ok(()));
    for entries in [0, 1, 3] {
        let error = embed_task(&["a", "b"], Some(write_request(entries)))
            .validate()
            .unwrap_err();
        let Contract(text) = error else {
            panic!("length mismatch must be a contract error");
        };
        assert!(text.contains(&format!("{entries} entries")), "{text}");
        assert!(text.contains("2 texts"), "{text}");
    }
}
