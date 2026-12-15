use std::collections::{BTreeMap, BTreeSet};

use syn::visit::{self, Visit};
use syn::{File, Item, Path, Stmt, UseTree};

use crate::parser::collect::describe;

pub fn colliding_types(
    file: &File,
    dependency_crates: &BTreeSet<String>,
    internal_types: &BTreeSet<&str>,
) -> BTreeSet<(String, String)> {
    let mut collector = ExternalTypes {
        dependency_crates,
        internal_types,
        scopes: Vec::new(),
        paths: BTreeSet::new(),
    };
    collector.visit_items(&file.items);
    collector.paths
}

type Scope = BTreeMap<String, Option<String>>;

struct ExternalTypes<'a> {
    dependency_crates: &'a BTreeSet<String>,
    internal_types: &'a BTreeSet<&'a str>,
    scopes: Vec<Scope>,
    paths: BTreeSet<(String, String)>,
}

impl ExternalTypes<'_> {
    fn visit_items(&mut self, items: &[Item]) {
        let parent = std::mem::replace(&mut self.scopes, vec![scope(items.iter())]);
        for item in items {
            self.visit_item(item);
        }
        self.scopes = parent;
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
        (self.dependency_crates.contains(root) || matches!(root, "std" | "core" | "alloc"))
            .then_some(root)
    }

    fn record(&mut self, path: &Path, prefix_len: usize) {
        if prefix_len < 2 {
            return;
        }
        let Some(last) = path.segments.iter().nth(prefix_len - 1) else { return };
        let name = last.ident.to_string();
        if !self.internal_types.contains(name.as_str()) {
            return;
        }
        let root = path.segments[0].ident.to_string();
        let Some(external) = self.external_root(&root, path.leading_colon.is_some()) else { return };
        let mut qualified = external.to_string();
        for segment in path.segments.iter().take(prefix_len).skip(1) {
            qualified.push_str("::");
            qualified.push_str(&segment.ident.to_string());
        }
        self.paths.insert((name, qualified));
    }

    fn associated_type(&mut self, path: &Path, qself: Option<&syn::QSelf>) {
        if let Some(qself) = qself {
            self.record(path, qself.position);
        } else if let Some(prefix_len) = associated_prefix_len(path) {
            self.record(path, prefix_len);
        }
    }

    fn constructor(&mut self, path: &Path, qself: Option<&syn::QSelf>) {
        let prefix_len = qself.map_or_else(
            || associated_prefix_len(path).unwrap_or(path.segments.len()),
            |qself| qself.position,
        );
        self.record(path, prefix_len);
    }
}

fn associated_prefix_len(path: &Path) -> Option<usize> {
    let prefix_len = path.segments.len().checked_sub(1)?;
    let owner = path.segments.iter().nth(prefix_len.checked_sub(1)?)?;
    let name = owner.ident.to_string();
    // Without name resolution, an associated item and a module member look alike.
    name.trim_start_matches("r#").starts_with(char::is_uppercase).then_some(prefix_len)
}

impl<'ast> Visit<'ast> for ExternalTypes<'_> {
    fn visit_item_mod(&mut self, item: &'ast syn::ItemMod) {
        if let Some((_, items)) = &item.content {
            self.visit_items(items);
        }
    }

    fn visit_block(&mut self, block: &'ast syn::Block) {
        self.scopes.push(scope(block.stmts.iter().filter_map(|stmt| match stmt {
            Stmt::Item(item) => Some(item),
            _ => None,
        })));
        visit::visit_block(self, block);
        self.scopes.pop();
    }

    fn visit_type_path(&mut self, ty: &'ast syn::TypePath) {
        self.record(&ty.path, ty.qself.as_ref().map_or(ty.path.segments.len(), |q| q.position));
        visit::visit_type_path(self, ty);
    }

    fn visit_trait_bound(&mut self, bound: &'ast syn::TraitBound) {
        self.record(&bound.path, bound.path.segments.len());
        visit::visit_trait_bound(self, bound);
    }

    fn visit_item_impl(&mut self, item: &'ast syn::ItemImpl) {
        if let Some((_, path, _)) = &item.trait_ {
            self.record(path, path.segments.len());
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

fn scope<'a>(items: impl Iterator<Item = &'a Item>) -> Scope {
    let mut scope = Scope::new();
    for item in items {
        match item {
            Item::Mod(item) => { scope.insert(item.ident.to_string(), None); }
            Item::Use(item) => shadow_imports(&item.tree, None, &mut scope),
            Item::ExternCrate(item) => {
                let root = item.ident.to_string();
                let name = item.rename.as_ref().map_or_else(|| root.clone(), |(_, alias)| alias.to_string());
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
    scope
}

fn shadow_imports(tree: &UseTree, parent: Option<&syn::Ident>, scope: &mut Scope) {
    match tree {
        UseTree::Path(path) => shadow_imports(&path.tree, Some(&path.ident), scope),
        UseTree::Group(group) => {
            for child in &group.items {
                shadow_imports(child, parent, scope);
            }
        }
        UseTree::Name(name) => {
            let binding = if name.ident == "self" { parent.unwrap_or(&name.ident) } else { &name.ident };
            scope.insert(binding.to_string(), None);
        }
        UseTree::Rename(rename) => { scope.insert(rename.rename.to_string(), None); }
        UseTree::Glob(_) => {}
    }
}

#[cfg(test)]
#[path = "test/external.rs"]
mod tests;
