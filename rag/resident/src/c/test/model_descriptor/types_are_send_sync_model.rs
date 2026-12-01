use crate::a::model_config_error::ModelConfigError;
use crate::c::model_descriptor::ModelDescriptor;
use std::marker::Send;
use std::marker::Sync;

#[test]
fn types_are_send_syncModel() {
    fn check<T: Send + Sync + 'static>() {}
    check::<ModelDescriptor>();
    check::<ModelConfigError>();
}
