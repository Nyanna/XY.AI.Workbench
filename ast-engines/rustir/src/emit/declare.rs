use crate::emit::imports::gate_attribute;

pub struct Declaration {
    pub name: String,
    pub public: bool,
    pub macros: bool,
    pub gate: Option<String>,
}

pub fn module_declarations(items: &[Declaration]) -> String {
    let mut text = String::new();
    for item in items {
        text.push_str(&gate_attribute(item.gate.as_deref()));
        if item.macros {
            text.push_str("#[macro_use]\n");
        }
        let visibility = if item.public { "pub" } else { "pub(crate)" };
        text.push_str(&format!("{visibility} mod {};\n", item.name));
    }
    text
}

#[cfg(test)]
#[path = "test/declare.rs"]
mod tests;
