#[path = "impl_task_abort/abort_enqueued.rs"]
mod abort_enqueued;
#[path = "impl_task_abort/abort_claimed.rs"]
mod abort_claimed;
#[path = "impl_task_abort/completion_wins.rs"]
mod completion_wins;
#[path = "impl_task_abort/complete_and_abort_race.rs"]
mod complete_and_abort_race;
#[path = "impl_task_abort/counting_wake.rs"]
mod counting_wake;
#[path = "impl_task_abort/abort_wakes_waiters.rs"]
mod abort_wakes_waiters;
