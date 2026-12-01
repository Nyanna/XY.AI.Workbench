use std::option::Option::None;
use std::option::Option::Some;
use std::string::String;

pub(crate) fn bias_tensor_name(weight_name: &str) -> String {
    match weight_name.strip_suffix("weight") {
        Some(stem) => format!("{stem}bias"),
        None => format!("{weight_name}bias"),
    }
}

#[cfg(test)]
#[path = "test/bias_tensor_name.rs"]
mod tests;
