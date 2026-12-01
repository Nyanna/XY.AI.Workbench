use crate::g::operation_descriptor::OperationDescriptor;
use crate::f::operation_params::OperationParams;
use crate::d::ram_data::RamData;
use std::marker::Send;
use std::marker::Sync;

#[test]
fn send_syncOperation() {
    fn check<T: Send + Sync>() {}
    check::<OperationDescriptor>();
    check::<OperationParams>();
    check::<RamData>();
}
