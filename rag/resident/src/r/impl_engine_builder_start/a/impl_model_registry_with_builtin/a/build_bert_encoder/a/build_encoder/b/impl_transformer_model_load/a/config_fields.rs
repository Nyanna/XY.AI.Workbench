use serde_json::Map;
use serde_json::Value;
use std::string::String;

pub(crate) struct ConfigFields<'a> {
    pub(crate) obj: &'a Map<String, Value>,
    pub(crate) path: String,
}
