use std::any::Any;
use std::fmt;
use std::marker::Send;
use std::marker::Sync;
use std::fmt::Debug;

pub(crate) trait KernelFunction: Send + Sync + Debug {
    fn symbol(&self) -> &str;
    fn as_any(&self) -> &dyn Any;
}
