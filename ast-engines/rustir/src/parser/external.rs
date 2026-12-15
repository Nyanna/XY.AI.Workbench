use std::collections::{BTreeMap, BTreeSet};
use syn::visit::{self, Visit};
use syn::{File, Generics, Item, Path, Stmt, UseTree};
use crate::ir::ExternalObject;
use crate::parser::collect::describe;
pub fn collect_external_objects(
    file: &File,
    dependency_crates: &BTreeSet<String>,
    local_roots: &BTreeSet<String>,
    objects: &mut BTreeMap<String, ExternalObject>,
) {
    let mut collector = ExternalObjects {
        dependency_crates,
        local_roots,
        scopes: Vec::new(),
        objects,
    };
    collector.visit_items(&file.items);
}
type Scope = BTreeMap<String, Option<String>>;
struct ExternalObjects<'a> {
    dependency_crates: &'a BTreeSet<String>,
    local_roots: &'a BTreeSet<String>,
    scopes: Vec<Scope>,
    objects: &'a mut BTreeMap<String, ExternalObject>,
}
impl ExternalObjects<'_> {
    fn visit_items(&mut self, items: &[Item]) {
        let parent = std::mem::take(&mut self.scopes);
        self.push_scope(items.iter());
        for item in items {
            self.visit_item(item);
        }
        self.scopes = parent;
    }
    fn is_external_root(&self, root: &str, absolute: bool) -> bool {
        absolute || self.dependency_crates.contains(root)
            || matches!(root, "std" | "core" | "alloc")
            || (!self.local_roots.contains(root)
                && root
                    .trim_start_matches("r#")
                    .starts_with(|c: char| c == '_' || c.is_lowercase()))
    }
    fn external_root<'a>(&'a self, root: &'a str, absolute: bool) -> Option<&'a str> {
        if matches!(root, "crate" | "self" | "super" | "Self") {
            return None;
        }
        if !absolute {
            for scope in self.scopes.iter().rev() {
                if let Some(binding) = scope.get(root) {
                    return binding.as_deref();
                }
            }
        }
        self.is_external_root(root, absolute).then_some(root)
    }
    fn qualified(
        &self,
        mut path: impl Iterator<Item = String>,
        absolute: bool,
    ) -> Option<String> {
        let root = path.next()?;
        Some(join_path(self.external_root(&root, absolute)?, path))
    }
    fn note(&mut self, path: String, is_type: bool) {
        let Some((_, name)) = path.rsplit_once("::") else { return };
        let existing = self.objects.get(name);
        if existing
            .is_none_or(|old| {
                (is_type && !old.is_type) || (is_type == old.is_type && path < old.path)
            })
        {
            self.objects.insert(name.to_string(), ExternalObject { path, is_type });
        }
    }
    fn record_type(&mut self, path: &Path, prefix_len: usize) {
        let segments = path
            .segments
            .iter()
            .take(prefix_len)
            .map(|s| s.ident.to_string());
        if let Some(qualified) = self.qualified(segments, path.leading_colon.is_some()) {
            self.note(qualified, true);
        }
    }
    fn associated_type(&mut self, path: &Path, qself: Option<&syn::QSelf>) {
        if let Some(qself) = qself {
            self.record_type(path, qself.position);
        } else if let Some(prefix_len) = associated_prefix_len(path) {
            self.record_type(path, prefix_len);
        }
    }
    fn constructor(&mut self, path: &Path, qself: Option<&syn::QSelf>) {
        let prefix_len = qself
            .map_or_else(
                || associated_prefix_len(path).unwrap_or(path.segments.len()),
                |qself| qself.position,
            );
        self.record_type(path, prefix_len);
    }
    fn push_scope<'a>(&mut self, items: impl Iterator<Item = &'a Item>) {
        let mut scope = Scope::new();
        let mut imports = Vec::new();
        for item in items {
            match item {
                Item::Mod(item) => {
                    scope.insert(item.ident.to_string(), None);
                }
                Item::Use(item) => {
                    explicit_imports(
                        &item.tree,
                        &mut Vec::new(),
                        item.leading_colon.is_some(),
                        &mut imports,
                    )
                }
                Item::ExternCrate(item) => {
                    let root = item.ident.to_string();
                    let name = item
                        .rename
                        .as_ref()
                        .map_or_else(|| root.clone(), |(_, alias)| alias.to_string());
                    scope.insert(name, (root != "self").then_some(root));
                }
                other => {
                    if let Some((name, kind)) = describe(other) {
                        if kind.lives_in_type_namespace() {
                            scope.insert(name, None);
                        }
                    }
                }
            }
        }
        for import in &imports {
            if import.binding != "_" {
                scope.entry(import.binding.clone()).or_default();
            }
        }
        self.scopes.push(scope);
        while !imports.is_empty() {
            let before = imports.len();
            imports.retain(|import| !self.resolve_import(import));
            if imports.len() == before {
                break;
            }
        }
    }
    fn resolve_import(&mut self, import: &Import) -> bool {
        let qualified = if import.path.as_slice() == [import.binding.as_str()]
            && self.is_external_root(&import.binding, import.absolute)
        {
            Some(import.binding.clone())
        } else {
            self.qualified(import.path.iter().cloned(), import.absolute)
        };
        let Some(path) = qualified else { return false };
        if import.binding != "_" {
            self.scopes
                .last_mut()
                .unwrap()
                .insert(import.binding.clone(), Some(path.clone()));
        }
        self.note(path, false);
        true
    }
    fn with_generics(
        &mut self,
        generics: Option<&Generics>,
        visit: impl FnOnce(&mut Self),
    ) {
        if let Some(generics) = generics {
            self.scopes
                .push(
                    generics
                        .type_params()
                        .map(|param| (param.ident.to_string(), None))
                        .collect(),
                );
            visit(self);
            self.scopes.pop();
        } else {
            visit(self);
        }
    }
}
fn join_path(root: &str, rest: impl Iterator<Item = String>) -> String {
    let mut path = root.to_string();
    for segment in rest {
        path.push_str("::");
        path.push_str(&segment);
    }
    path
}
fn associated_prefix_len(path: &Path) -> Option<usize> {
    let prefix_len = path.segments.len().checked_sub(1)?;
    let owner = path.segments.iter().nth(prefix_len.checked_sub(1)?)?;
    let name = owner.ident.to_string();
    name.trim_start_matches("r#").starts_with(char::is_uppercase).then_some(prefix_len)
}
impl<'ast> Visit<'ast> for ExternalObjects<'_> {
    fn visit_item(&mut self, item: &'ast Item) {
        let generics = match item {
            Item::Enum(item) => Some(&item.generics),
            Item::Fn(item) => Some(&item.sig.generics),
            Item::Impl(item) => Some(&item.generics),
            Item::Struct(item) => Some(&item.generics),
            Item::Trait(item) => Some(&item.generics),
            Item::TraitAlias(item) => Some(&item.generics),
            Item::Type(item) => Some(&item.generics),
            Item::Union(item) => Some(&item.generics),
            _ => None,
        };
        self.with_generics(generics, |visitor| visit::visit_item(visitor, item));
    }
    fn visit_impl_item(&mut self, item: &'ast syn::ImplItem) {
        let generics = match item {
            syn::ImplItem::Fn(item) => Some(&item.sig.generics),
            syn::ImplItem::Type(item) => Some(&item.generics),
            _ => None,
        };
        self.with_generics(generics, |visitor| visit::visit_impl_item(visitor, item));
    }
    fn visit_trait_item(&mut self, item: &'ast syn::TraitItem) {
        let generics = match item {
            syn::TraitItem::Fn(item) => Some(&item.sig.generics),
            syn::TraitItem::Type(item) => Some(&item.generics),
            _ => None,
        };
        self.with_generics(generics, |visitor| visit::visit_trait_item(visitor, item));
    }
    fn visit_item_mod(&mut self, item: &'ast syn::ItemMod) {
        if let Some((_, items)) = &item.content {
            self.visit_items(items);
        }
    }
    fn visit_block(&mut self, block: &'ast syn::Block) {
        self.push_scope(
            block
                .stmts
                .iter()
                .filter_map(|stmt| match stmt {
                    Stmt::Item(item) => Some(item),
                    _ => None,
                }),
        );
        visit::visit_block(self, block);
        self.scopes.pop();
    }
    fn visit_type_path(&mut self, ty: &'ast syn::TypePath) {
        self.record_type(
            &ty.path,
            ty.qself.as_ref().map_or(ty.path.segments.len(), |q| q.position),
        );
        visit::visit_type_path(self, ty);
    }
    fn visit_trait_bound(&mut self, bound: &'ast syn::TraitBound) {
        self.record_type(&bound.path, bound.path.segments.len());
        visit::visit_trait_bound(self, bound);
    }
    fn visit_item_impl(&mut self, item: &'ast syn::ItemImpl) {
        if let Some((_, path, _)) = &item.trait_ {
            self.record_type(path, path.segments.len());
        }
        visit::visit_item_impl(self, item);
    }
    fn visit_expr_path(&mut self, expr: &'ast syn::ExprPath) {
        self.associated_type(&expr.path, expr.qself.as_ref());
        visit::visit_expr_path(self, expr);
    }
    fn visit_expr_struct(&mut self, expr: &'ast syn::ExprStruct) {
        self.constructor(&expr.path, expr.qself.as_ref());
        visit::visit_expr_struct(self, expr);
    }
    fn visit_pat_struct(&mut self, pat: &'ast syn::PatStruct) {
        self.constructor(&pat.path, pat.qself.as_ref());
        visit::visit_pat_struct(self, pat);
    }
    fn visit_pat_tuple_struct(&mut self, pat: &'ast syn::PatTupleStruct) {
        self.constructor(&pat.path, pat.qself.as_ref());
        visit::visit_pat_tuple_struct(self, pat);
    }
}
struct Import {
    path: Vec<String>,
    binding: String,
    absolute: bool,
}
fn explicit_imports(
    tree: &UseTree,
    prefix: &mut Vec<String>,
    absolute: bool,
    out: &mut Vec<Import>,
) {
    let (target, alias) = match tree {
        UseTree::Path(path) => {
            prefix.push(path.ident.to_string());
            explicit_imports(&path.tree, prefix, absolute, out);
            prefix.pop();
            return;
        }
        UseTree::Group(group) => {
            for child in &group.items {
                explicit_imports(child, prefix, absolute, out);
            }
            return;
        }
        UseTree::Name(name) => (name.ident.to_string(), None),
        UseTree::Rename(rename) => {
            (rename.ident.to_string(), Some(rename.rename.to_string()))
        }
        UseTree::Glob(_) => return,
    };
    let mut path = prefix.clone();
    if target != "self" {
        path.push(target);
    }
    if let Some(name) = path.last() {
        let binding = alias.unwrap_or_else(|| name.clone());
        out.push(Import { path, binding, absolute });
    }
}
#[cfg(test)]
#[path = "test/external.rs"]
mod tests;
