use std::time::Duration;
use std::time::Instant;

pub(crate) fn deadline(now: Instant, wait: Duration) -> Instant {
    now.checked_add(wait).unwrap_or(now)
}
