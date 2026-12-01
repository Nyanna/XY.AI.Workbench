use crate::b::compile_request::CompileRequest;
use std::sync::Mutex as StdMutex;
use std::sync::Mutex;
use std::sync::atomic::AtomicUsize;
use std::vec::Vec;

pub(crate) struct CapturingCompiler {
    pub(crate) calls: AtomicUsize,
    pub(crate) requests: StdMutex<Vec<CompileRequest>>,
}
