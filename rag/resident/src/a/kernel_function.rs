use std::any::Any;
use std::fmt::Debug;
use std::marker::Send;
use std::marker::Sync;

pub(crate) trait KernelFunction: Send + Sync + Debug {
    fn symbol(&self) -> &str;
    fn as_any(&self) -> &dyn Any;
}
