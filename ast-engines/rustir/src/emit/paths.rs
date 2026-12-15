use std::collections::BTreeSet;
use proc_macro2::{Ident, TokenStream, TokenTree};
use syn::visit::Visit;
use syn::{File, ItemUse, UseTree};
use crate::emit::edits::{Edit, Source};
use crate::emit::layout::Layout;
use proc_macro2::TokenTree::{Ident as TokenTreeIdent, Punct};
use syn::{Macro, Path};
use syn::UseTree::{Path as UseTreePath, Rename};
use syn::visit::{visit_macro, visit_path};
struct PathRewriter<'a> {
    source: &'a Source<'a>,
    layout: &'a Layout,
    qualifiers: &'a BTreeSet<String>,
    module_aliases: &'a BTreeSet<String>,
    external_bindings: &'a BTreeSet<&'a str>,
    edits: Vec<Edit>,
}
impl PathRewriter<'_> {
    fn is_relative(&self, name: &str) -> bool {
        matches!(name, "crate" | "self" | "super") || self.qualifiers.contains(name)
            || self.module_aliases.contains(name)
    }
    fn rewrite(&self, idents: &[Ident]) -> Option<Edit> {
        let first = idents.first()?;
        let root = first.to_string();
        if self.external_bindings.contains(root.as_str()) || !self.is_relative(&root) {
            return None;
        }
        let mut target = None;
        for ident in idents.iter().skip(1) {
            let name = ident.to_string();
            if let Some(module) = self.layout.rewritable(&name) {
                target = Some((ident.span(), format!("crate::{module}::{name}")));
            }
            if !self.is_relative(&name) {
                break;
            }
        }
        let (last, text) = target?;
        Some(Edit {
            start: self.source.start_of(first.span()),
            end: self.source.end_of(last),
            text,
        })
    }
    fn scan_tokens(&mut self, tokens: TokenStream) {
        let trees: Vec<TokenTree> = tokens.into_iter().collect();
        let mut index = 0;
        while index < trees.len() {
            match &trees[index] {
                TokenTree::Group(group) => {
                    self.scan_tokens(group.stream());
                    index += 1;
                }
                TokenTreeIdent(first) => {
                    let mut idents = vec![first.clone()];
                    index += 1;
                    while let Some(ident) = path_continuation(&trees, index) {
                        idents.push(ident);
                        index += 3;
                    }
                    self.edits.extend(self.rewrite(&idents));
                }
                _ => index += 1,
            }
        }
    }
}
fn path_continuation(trees: &[TokenTree], index: usize) -> Option<Ident> {
    match (trees.get(index), trees.get(index + 1), trees.get(index + 2)) {
        (
            Some(Punct(a)),
            Some(Punct(b)),
            Some(TokenTreeIdent(ident)),
        ) if a.as_char() == ':' && b.as_char() == ':' => Some(ident.clone()),
        _ => None,
    }
}
impl<'ast> Visit<'ast> for PathRewriter<'_> {
    fn visit_path(&mut self, path: &'ast Path) {
        let idents: Vec<Ident> = path.segments.iter().map(|s| s.ident.clone()).collect();
        self.edits.extend(self.rewrite(&idents));
        visit_path(self, path);
    }
    fn visit_macro(&mut self, mac: &'ast Macro) {
        self.scan_tokens(mac.tokens.clone());
        visit_macro(self, mac);
    }
    fn visit_item_use(&mut self, item: &'ast ItemUse) {
        if let UseTreePath(step) = &item.tree {
            if self.external_bindings.contains(step.ident.to_string().as_str()) {
                return;
            }
        }
        let internal = leading_module(&item.tree)
            .is_some_and(|name| self.is_relative(&name));
        if !internal {
            return;
        }
        let mut leaves = Vec::new();
        renamed_leaves(&item.tree, &mut leaves);
        if !leaves.iter().all(|leaf| self.qualifiers.contains(leaf)) {
            return;
        }
        let first = item
            .attrs
            .first()
            .map_or(item.use_token.span, |attr| attr.pound_token.span);
        self.edits
            .push(Edit {
                start: self.source.start_of(first),
                end: self.source.end_of(item.semi_token.span),
                text: String::new(),
            });
    }
}
fn leading_module(tree: &UseTree) -> Option<String> {
    match tree {
        UseTreePath(step) => {
            let name = step.ident.to_string();
            if matches!(name.as_str(), "crate" | "self" | "super") {
                leading_module(&step.tree)
            } else {
                Some(name)
            }
        }
        _ => None,
    }
}
fn renamed_leaves(tree: &UseTree, out: &mut Vec<String>) {
    match tree {
        Rename(rename) => out.push(rename.ident.to_string()),
        UseTreePath(step) => renamed_leaves(&step.tree, out),
        UseTree::Group(group) => {
            for item in &group.items {
                renamed_leaves(item, out);
            }
        }
        _ => {}
    }
}
pub fn path_edits(
    file: &File,
    source: &Source,
    layout: &Layout,
    qualifiers: &BTreeSet<String>,
    module_aliases: &BTreeSet<String>,
    external_bindings: &BTreeSet<&str>,
) -> Vec<Edit> {
    let mut rewriter = PathRewriter {
        source,
        layout,
        qualifiers,
        module_aliases,
        external_bindings,
        edits: Vec::new(),
    };
    rewriter.visit_file(file);
    rewriter.edits
}
#[cfg(test)]
#[path = "test/paths.rs"]
mod tests;
