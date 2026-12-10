#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::compile_fn::CompileFn;
use crate::b::compile_request::CompileRequest;
use std::boxed::Box;
use std::sync::Mutex as StdMutex;
use std::sync::Mutex;
use std::sync::atomic::AtomicUsize;
use std::vec::Vec;

pub(crate) struct MockCompilerKernel {
    pub(crate) calls: AtomicUsize,
    pub(crate) requests: StdMutex<Vec<CompileRequest>>,
    pub(crate) f: Box<CompileFn>,
}
