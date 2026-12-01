use std::any::Any;
use std::marker::Send;
use std::option::Option::Some;
use std::option::Option;
use std::string::String;

/// Text of a panic payload; `None` if the payload is neither `&str` nor `String`.
pub(crate) fn panic_payload_text(payload: &(dyn Any + Send)) -> Option<&str> {
    if let Some(s) = payload.downcast_ref::<&str>() {
        Some(s)
    } else {
        payload.downcast_ref::<String>().map(String::as_str)
    }
}

#[cfg(test)]
#[path = "test/panic_payload_text.rs"]
mod tests;
