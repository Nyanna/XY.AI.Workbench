use crate::b::inner_completion::InnerCompletion;
use std::default::Default;
use std::sync::Mutex;

#[derive(Debug, Default)]
pub(crate) struct SharedCompletion {
    pub(crate) inner: Mutex<InnerCompletion>,
}
