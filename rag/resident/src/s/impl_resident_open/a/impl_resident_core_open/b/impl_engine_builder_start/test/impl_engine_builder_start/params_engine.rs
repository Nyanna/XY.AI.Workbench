use crate::a::task_params::TaskParams;
use std::convert::Into;
use std::default::Default;

pub(crate) fn paramsEngine(priority: u8) -> TaskParams {
    TaskParams {
        priority: priority.into(),
        ..TaskParams::default()
    }
}
