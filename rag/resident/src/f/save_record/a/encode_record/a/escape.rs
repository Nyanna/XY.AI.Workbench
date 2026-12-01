use std::string::String;

pub(crate) fn escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        if is_escaped(c) {
            out.push_str(&format!("%{:02X}", c as u8));
        } else {
            out.push(c);
        }
    }
    out
}

pub(crate) fn is_escaped(c: char) -> bool {
    matches!(c, '%' | '|' | ';' | '=' | '\n' | '\r')
}
