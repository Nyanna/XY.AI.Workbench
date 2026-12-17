use crate::a::precision::Precision;
use crate::a::task_options::TaskOptions;

impl Default for TaskOptions {
    fn default() -> Self {
        Self { precision: Precision::FASTEST }
    }
}
