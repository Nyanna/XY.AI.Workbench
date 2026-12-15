use std::collections::{BTreeMap, BTreeSet};
use crate::ir::{arrange, host_tests, Node, ObjectKind, ObjectTable, RootExport, Scope};
use crate::ir::ObjectKind::Macro;
const RESERVED: &[&str] = &[
    "abstract",
    "alloc",
    "as",
    "async",
    "await",
    "become",
    "box",
    "break",
    "const",
    "continue",
    "core",
    "crate",
    "do",
    "dyn",
    "else",
    "enum",
    "extern",
    "false",
    "final",
    "fn",
    "for",
    "gen",
    "if",
    "impl",
    "in",
    "let",
    "lib",
    "loop",
    "macro",
    "main",
    "match",
    "mod",
    "move",
    "mut",
    "override",
    "priv",
    "proc_macro",
    "pub",
    "ref",
    "return",
    "self",
    "static",
    "std",
    "struct",
    "super",
    "test",
    "trait",
    "true",
    "try",
    "type",
    "typeof",
    "unsafe",
    "unsized",
    "use",
    "virtual",
    "where",
    "while",
    "yield",
];
const LETTERS: usize = 26;
#[derive(Debug, Default)]
pub struct Layout {
    modules: BTreeMap<String, String>,
    macros: BTreeSet<String>,
    used: BTreeSet<String>,
    root_names: BTreeSet<String>,
    children: BTreeMap<String, Vec<Child>>,
    tests: BTreeMap<String, Vec<String>>,
    hosted: BTreeSet<String>,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Child {
    pub name: String,
    pub object: Option<String>,
}
impl Layout {
    pub fn new(table: &ObjectTable, gates: &BTreeMap<String, String>) -> Self {
        Self::with_exports(table, gates, &[])
    }
    pub fn with_exports(
        table: &ObjectTable,
        gates: &BTreeMap<String, String>,
        exports: &[RootExport],
    ) -> Self {
        let roots = exports.iter().map(|export| export.target.as_str()).collect();
        let hosting = host_tests(table, gates, &roots);
        let root_names = exports
            .iter()
            .filter(|export| {
                table
                    .get(&export.target)
                    .is_some_and(|object| object.kind.lives_in_type_namespace())
            })
            .map(|export| export.name.trim_start_matches("r#").to_string())
            .collect();
        let mut layout = Self {
            root_names,
            ..Self::default()
        };
        let crowded = crowded_stems(table);
        let mut leaves = BTreeMap::new();
        for object in table
            .iter()
            .filter(|object| {
                !hosting.groups.iter().any(|group| group.tests.contains(&object.name))
            })
        {
            let module = layout
                .claim_module(object.name.as_str(), object.kind, &crowded);
            leaves.insert(object.name.clone(), module);
            if object.kind == Macro {
                layout.macros.insert(object.name.clone());
            }
        }
        let top = layout.place_scope(&arrange(&hosting.edges), "", &leaves);
        layout.children.insert(String::new(), top);
        let order = layout.declaration_order();
        for group in &hosting.groups {
            let Some(parent) = layout.host_module(&group.uses, &order) else {
                continue;
            };
            for name in &group.tests {
                let Some(object) = table.get(name) else {
                    continue;
                };
                let leaf = layout.claim_module(name, object.kind, &crowded);
                layout.modules.insert(name.clone(), format!("{parent}::tests::{leaf}"));
                layout.tests.entry(parent.clone()).or_default().push(name.clone());
                layout.hosted.insert(name.clone());
            }
        }
        layout
    }
    fn declaration_order(&self) -> Vec<String> {
        let mut order = Vec::new();
        self.collect_order("", &mut order);
        order
    }
    fn collect_order(&self, key: &str, order: &mut Vec<String>) {
        for child in self.children(key) {
            match &child.object {
                Some(object) => order.push(object.clone()),
                None => self.collect_order(&join(key, &child.name), order),
            }
        }
    }
    fn host_module(&self, uses: &BTreeSet<String>, order: &[String]) -> Option<String> {
        let last = uses
            .iter()
            .filter_map(|name| order.iter().position(|other| other == name))
            .max()
            .unwrap_or(0);
        let hostable = |name: &&String| !self.macros.contains(*name);
        order
            .iter()
            .skip(last)
            .find(hostable)
            .or_else(|| order[..last.min(order.len())].iter().rev().find(hostable))
            .and_then(|host| self.modules.get(host).cloned())
    }
    fn place_scope(
        &mut self,
        scope: &Scope,
        dir: &str,
        leaves: &BTreeMap<String, String>,
    ) -> Vec<Child> {
        let reserved = if dir.is_empty() { self.root_names.len() } else { 0 };
        let mut width = layer_width(scope.layers.len());
        if reserved > 0 {
            while LETTERS.pow(width as u32)
                - self
                    .root_names
                    .iter()
                    .filter(|name| name.len() == width && is_layer_name(name))
                    .count() < scope.layers.len()
            {
                width += 1;
            }
        }
        let mut names = (0..).map(|index| layer_name(index, width));
        let mut declared = Vec::new();
        for layer in &scope.layers {
            let name = names
                .find(|name| !dir.is_empty() || !self.root_names.contains(name))
                .expect("layer name");
            let path = join(dir, &name);
            let mut entries = Vec::new();
            for node in layer {
                self.place_node(node, &path, leaves, &mut entries);
            }
            self.children.insert(path, entries);
            declared.push(Child { name, object: None });
        }
        declared
    }
    fn place_node(
        &mut self,
        node: &Node,
        dir: &str,
        leaves: &BTreeMap<String, String>,
        entries: &mut Vec<Child>,
    ) {
        if node.inner.layers.is_empty() {
            for member in &node.members {
                self.place_leaf(member, dir, leaves, entries);
            }
            return;
        }
        let head = leaves[&node.members[0]].clone();
        let scope_dir = join(dir, &head);
        entries.push(Child { name: head, object: None });
        let mut inside = self.place_scope(&node.inner, &scope_dir, leaves);
        for member in &node.members {
            self.place_leaf(member, &scope_dir, leaves, &mut inside);
        }
        self.children.insert(scope_dir, inside);
    }
    fn place_leaf(
        &mut self,
        member: &str,
        dir: &str,
        leaves: &BTreeMap<String, String>,
        entries: &mut Vec<Child>,
    ) {
        let leaf = leaves[member].clone();
        self.modules.insert(member.to_string(), join(dir, &leaf));
        entries
            .push(Child {
                name: leaf,
                object: Some(member.to_string()),
            });
    }
    fn claim_module(
        &mut self,
        name: &str,
        kind: ObjectKind,
        crowded: &BTreeSet<String>,
    ) -> String {
        let short = module_stem(&strip_arguments(name));
        let mut base = if crowded.contains(&short) { module_stem(name) } else { short };
        if RESERVED.contains(&base.as_str()) || is_layer_name(&base) {
            base.push('_');
        }
        let module = self.free_module(&base, kind);
        self.used.insert(module.clone());
        module
    }
    fn free_module(&self, base: &str, kind: ObjectKind) -> String {
        let labelled = format!("{base}_{}", kind.label());
        [base.to_string(), labelled.clone()]
            .into_iter()
            .find(|candidate| !self.used.contains(candidate))
            .or_else(|| {
                (2..)
                    .map(|number| format!("{labelled}_{number}"))
                    .find(|candidate| !self.used.contains(candidate))
            })
            .unwrap_or(labelled)
    }
    pub fn module(&self, object: &str) -> Option<&str> {
        self.modules.get(object).map(String::as_str)
    }
    pub fn share_module(&mut self, object: &str, host: &str) {
        if let Some(module) = self.modules.get(host).cloned() {
            self.modules.insert(object.to_string(), module);
        }
    }
    pub fn children(&self, dir: &str) -> &[Child] {
        self.children.get(dir).map(Vec::as_slice).unwrap_or(&[])
    }
    pub fn tests_in(&self, module: &str) -> &[String] {
        self.tests.get(module).map(Vec::as_slice).unwrap_or(&[])
    }
    pub fn is_hosted(&self, object: &str) -> bool {
        self.hosted.contains(object)
    }
    pub fn is_macro(&self, object: &str) -> bool {
        self.macros.contains(object)
    }
    pub fn rewritable(&self, object: &str) -> Option<&str> {
        if self.is_macro(object) {
            return None;
        }
        self.module(object)
    }
}
pub fn is_layer_name(name: &str) -> bool {
    !name.is_empty() && name.len() <= 2
        && name.bytes().all(|byte| byte.is_ascii_lowercase())
}
fn layer_width(layers: usize) -> usize {
    let mut width = 1;
    let mut capacity = LETTERS;
    while capacity < layers {
        width += 1;
        capacity *= LETTERS;
    }
    width
}
fn layer_name(index: usize, width: usize) -> String {
    let mut letters = vec!['a'; width];
    let mut rest = index;
    for slot in letters.iter_mut().rev() {
        *slot = char::from(b'a' + (rest % LETTERS) as u8);
        rest /= LETTERS;
    }
    letters.into_iter().collect()
}
fn join(dir: &str, name: &str) -> String {
    if dir.is_empty() { name.to_string() } else { format!("{dir}::{name}") }
}
const MAX_STEM: usize = 80;
fn strip_arguments(name: &str) -> String {
    let mut out = String::new();
    let mut depth = 0usize;
    let mut previous = ' ';
    for c in name.chars() {
        match c {
            '<' => depth += 1,
            '>' if previous != '-' && depth > 0 => depth -= 1,
            _ if depth == 0 => out.push(c),
            _ => {}
        }
        previous = c;
    }
    out
}
fn crowded_stems(table: &ObjectTable) -> BTreeSet<String> {
    let mut seen = BTreeSet::new();
    let mut crowded = BTreeSet::new();
    for object in table.iter() {
        let stem = module_stem(&strip_arguments(&object.name));
        if !seen.insert(stem.clone()) {
            crowded.insert(stem);
        }
    }
    crowded
}
fn module_stem(name: &str) -> String {
    if name.chars().all(|c| c.is_alphanumeric() || c == '_') {
        return snake_case(name);
    }
    let mut plain = String::new();
    for c in name.chars() {
        if c.is_alphanumeric() || c == '_' {
            plain.push(c);
        } else if !plain.ends_with('_') {
            plain.push('_');
        }
    }
    let snake = snake_case(plain.trim_end_matches('_'));
    let shortened: String = snake.chars().take(MAX_STEM).collect();
    match shortened.trim_end_matches('_') {
        "" => "_".to_string(),
        trimmed => trimmed.to_string(),
    }
}
pub fn snake_case(name: &str) -> String {
    let chars: Vec<char> = name
        .chars()
        .map(|c| if c.is_alphanumeric() || c == '_' { c } else { '_' })
        .collect();
    let mut out = String::new();
    for (index, &current) in chars.iter().enumerate() {
        if current.is_uppercase() {
            let previous = index.checked_sub(1).map(|p| chars[p]);
            let next = chars.get(index + 1);
            let boundary = previous
                .is_some_and(|prev| {
                    prev != '_'
                        && (prev.is_lowercase() || prev.is_ascii_digit()
                            || (prev.is_uppercase()
                                && next.is_some_and(|n| n.is_lowercase())))
                });
            if boundary {
                out.push('_');
            }
            out.extend(current.to_lowercase());
        } else {
            out.push(current);
        }
    }
    if out.is_empty() || out.starts_with(|c: char| c.is_ascii_digit()) {
        out.insert(0, '_');
    }
    out
}
#[cfg(test)]
#[path = "test/layout.rs"]
mod tests;
