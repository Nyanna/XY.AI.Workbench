use std::clone::Clone;
use std::cmp::PartialEq;
use std::option::Option;
use std::time::Duration;

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct BudgetStatus {
    pub(crate) limit: Option<Duration>,
    pub(crate) elapsed: Duration,
    pub(crate) exhausted: bool,
}
