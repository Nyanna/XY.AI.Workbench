#[path = "impl_task_context_new/concurrent_completion_single_winner.rs"]
pub(crate) mod concurrent_completion_single_winner;
#[path = "impl_task_context_new/concurrent_fail_single_winner.rs"]
pub(crate) mod concurrent_fail_single_winner;
#[path = "impl_task_context_new/fail_after_success_still_true.rs"]
pub(crate) mod fail_after_success_still_true;
#[path = "impl_task_context_new/new_defaults.rs"]
pub(crate) mod new_defaults;
#[cfg(all(test, all (test , debug_assertions), debug_assertions))]
#[path = "impl_task_context_new/underflow_panics_in_debug.rs"]
pub(crate) mod underflow_panics_in_debug;
#[cfg(all(test, all (test , not (debug_assertions)), not (debug_assertions)))]
#[path = "impl_task_context_new/underflow_returns_false_in_release.rs"]
pub(crate) mod underflow_returns_false_in_release;
