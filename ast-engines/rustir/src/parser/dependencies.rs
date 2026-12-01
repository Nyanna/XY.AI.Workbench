use std::collections::BTreeSet;
use proc_macro2::{TokenStream, TokenTree};
use syn::visit::{self, Visit};
use syn::Item;
use syn::{ExprMethodCall, ImplItem, ItemImpl};
#[derive(Default)]
struct NameCollector {
    names: BTreeSet<String>,
    calls: BTreeSet<String>,
}
impl NameCollector {
    fn insert_name(&mut self, name: &str) {
        if !matches!(name, "crate" | "self" | "super" | "Self") {
            self.names.insert(name.to_string());
        }
    }
    fn scan_tokens(&mut self, tokens: TokenStream) {
        for tree in tokens {
            match tree {
                TokenTree::Ident(ident) => {
                    self.calls.insert(ident.to_string());
                    self.names.insert(ident.to_string());
                }
                TokenTree::Group(group) => self.scan_tokens(group.stream()),
                TokenTree::Literal(literal) => self.scan_captures(&literal.to_string()),
                _ => {}
            }
        }
    }
    fn scan_captures(&mut self, literal: &str) {
        let mut chars = literal.chars().peekable();
        while let Some(current) = chars.next() {
            if current != '{' {
                continue;
            }
            if chars.peek() == Some(&'{') {
                chars.next();
                continue;
            }
            let name: String = chars
                .by_ref()
                .take_while(|c| c.is_alphanumeric() || *c == '_')
                .collect();
            if name.starts_with(|c: char| c.is_alphabetic() || c == '_') {
                self.names.insert(name);
            }
        }
    }
}
impl<'ast> Visit<'ast> for NameCollector {
    fn visit_path(&mut self, path: &'ast syn::Path) {
        let segments: Vec<String> = path
            .segments
            .iter()
            .map(|s| s.ident.to_string())
            .collect();
        if let Some((last, leading)) = segments.split_last() {
            self.insert_name(last);
            if let Some(parent) = leading
                .last()
                .filter(|s| s.starts_with(char::is_uppercase))
            {
                self.insert_name(parent);
            }
        }
        visit::visit_path(self, path);
    }
    fn visit_macro(&mut self, mac: &'ast syn::Macro) {
        self.visit_path(&mac.path);
        self.scan_tokens(mac.tokens.clone());
    }
    fn visit_expr_method_call(&mut self, call: &'ast ExprMethodCall) {
        self.calls.insert(call.method.to_string());
        visit::visit_expr_method_call(self, call);
    }
}
pub fn item_names(item: &Item) -> BTreeSet<String> {
    let mut collector = NameCollector::default();
    collector.visit_item(item);
    collector.names
}
pub fn header_names(block: &ItemImpl) -> BTreeSet<String> {
    let mut collector = NameCollector::default();
    collector.visit_generics(&block.generics);
    collector.visit_type(&block.self_ty);
    if let Some((_, path, _)) = &block.trait_ {
        collector.visit_path(path);
    }
    collector.names
}
pub fn member_names(member: &ImplItem) -> BTreeSet<String> {
    let mut collector = NameCollector::default();
    collector.visit_impl_item(member);
    collector.names
}
pub struct Usage {
    pub names: BTreeSet<String>,
    pub calls: BTreeSet<String>,
}
pub fn usage(body: &str) -> Option<Usage> {
    let file = syn::parse_file(body).ok()?;
    let mut collector = NameCollector::default();
    collector.visit_file(&file);
    Some(Usage {
        names: collector.names,
        calls: collector.calls,
    })
}
#[cfg(test)]
#[path = "test/dependencies.rs"]
mod tests;
