use std::time::Duration;

pub(crate) const RACY_WINDOW: Duration = Duration::from_secs(2);

#[cfg(test)]
#[path = "test/racy_window.rs"]
mod tests;
