use crate::a::adapter_error::AdapterError;
use crate::a::device_block::DeviceBlock;
use crate::c::lib_kernel_entry::LibKernelEntry;
use crate::a::lib_tensor::LibTensor;
use crate::d::library_kernel_source::LibraryKernelSource;
use std::marker::Send;
use std::marker::Sync;

#[test]
fn types_are_send_syncLibrary() {
    fn assert_send_sync<T: Send + Sync + 'static>() {}
    assert_send_sync::<LibTensor>();
    assert_send_sync::<DeviceBlock>();
    assert_send_sync::<LibraryKernelSource>();
    assert_send_sync::<LibKernelEntry>();
    assert_send_sync::<AdapterError>();
}
