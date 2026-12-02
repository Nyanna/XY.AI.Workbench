use crate::t::resident_fixtures::search_task::search_task;
use crate::t::resident_task::ResidentTask;
use crate::t::resident_task_error::ResidentTaskError;

#[test]
fn empty_query_is_rejected() {
    assert_eq!(search_task(3).validate(), Ok(()));
    let mut task = search_task(3);
    if let ResidentTask::Search { query, .. } = &mut task {
        query.clear();
    }
    assert!(matches!(task.validate(), Err(ResidentTaskError::Contract(_))));
}
