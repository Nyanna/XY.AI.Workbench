use std::any::Any;
use std::marker::Send;
use std::option::Option::Some;
use std::string::String;
use std::string::ToString;

/// Message of a caught panic.
pub(crate) fn panic_reason(payload: &(dyn Any + Send)) -> String {
    if let Some(message) = payload.downcast_ref::<&str>() {
        return format!("panicked: {message}");
    }
    if let Some(message) = payload.downcast_ref::<String>() {
        return format!("panicked: {message}");
    }
    "panicked".to_string()
}
