use crate::a::adapter_error::AdapterError;
use crate::a::lib_tensor::LibTensor;
use std::marker::Send;
use std::marker::Sync;
use std::ops::Fn;
use std::result::Result;
use std::sync::Arc;
use std::vec::Vec;

pub(crate) type LibKernelFn = Arc<
    dyn Fn(&[LibTensor]) -> Result<Vec<LibTensor>, AdapterError> + Send + Sync,
>;
