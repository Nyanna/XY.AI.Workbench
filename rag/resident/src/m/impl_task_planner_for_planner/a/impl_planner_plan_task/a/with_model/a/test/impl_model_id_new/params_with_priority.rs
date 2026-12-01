use crate::a::task_params::TaskParams;
use std::default::Default;

pub(crate) fn params_with_priority(priority: i32) -> TaskParams {
    TaskParams {
        priority,
        ..TaskParams::default()
    }
}
