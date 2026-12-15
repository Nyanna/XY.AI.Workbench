use std::string::String;
use std::string::ToString;

pub(crate) fn mismatch_text(parts: &[(&str, String, String)]) -> String {
    let mut text = "Indexdatei nicht kompatibel:".to_string();
    for (key, expected, found) in parts {
        text.push_str(&format!(" [{key}: erwartet '{expected}', gefunden '{found}']"));
    }
    text
}
