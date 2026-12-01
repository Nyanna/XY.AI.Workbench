use crate::f::task::Task;
use std::string::String;

pub(crate) type TestTaskStep = Task<String, String, String>;
