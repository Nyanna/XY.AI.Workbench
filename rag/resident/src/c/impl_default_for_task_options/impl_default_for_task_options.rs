use crate::a::precision::Precision;
use crate::b::task_options::TaskOptions;
use std::default::Default;

impl Default for TaskOptions {
    fn default() -> Self {
        Self { precision: Precision::FASTEST }
    }
}
