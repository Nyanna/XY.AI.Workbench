use crate::t::resident_fixtures::embed_task::embed_task;
use crate::t::resident_fixtures::write_request::write_request;
use crate::t::resident_task_error::ResidentTaskError;

#[test]
fn entries_must_match_texts() {
    assert_eq!(embed_task(&["a", "b"], None).validate(), Ok(()));
    assert_eq!(embed_task(&["a", "b"], Some(write_request(2))).validate(), Ok(()));
    for entries in [0, 1, 3] {
        let error = embed_task(&["a", "b"], Some(write_request(entries)))
            .validate()
            .unwrap_err();
        let ResidentTaskError::Contract(text) = error else {
            panic!("length mismatch must be a contract error");
        };
        assert!(text.contains(&format!("{entries} entries")), "{text}");
        assert!(text.contains("2 texts"), "{text}");
    }
}
