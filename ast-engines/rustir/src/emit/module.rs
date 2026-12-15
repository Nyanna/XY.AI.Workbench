use std::collections::{BTreeMap, BTreeSet};
use crate::emit::edits::{apply_edits, Edit, Source};
use crate::emit::imports::{test_gate_attribute, use_block};
use crate::emit::layout::Layout;
use crate::emit::paths::path_edits;
use crate::emit::visibility::{visibility_edits, Exposure};
use crate::ir::{without_test, Object, Project};
use crate::emit::visibility::Exposure::{Crate, Private, Public};
use syn::visit::Visit;
use syn::{parse_file, Attribute};
pub struct ModuleSource {
    pub text: String,
    pub public: bool,
}
struct Rewritten {
    text: String,
    public: bool,
}
fn exposure_of(
    incoming: &BTreeMap<String, BTreeSet<String>>,
    object: &Object,
    entry: bool,
) -> Exposure {
    if entry {
        Public
    } else if incoming.contains_key(&object.name) {
        Crate
    } else {
        Private
    }
}
struct TestCfgEdits<'a> {
    source: &'a Source<'a>,
    body: &'a str,
    edits: Vec<Edit>,
}
impl<'ast> Visit<'ast> for TestCfgEdits<'_> {
    fn visit_attribute(&mut self, attr: &'ast Attribute) {
        if !attr.path().is_ident("cfg") {
            return;
        }
        let Ok(list) = attr.meta.require_list() else {
            return;
        };
        let predicate = list.tokens.to_string();
        let edit = match without_test(&predicate) {
            Some(gate) if gate == predicate => return,
            Some(text) => {
                let span = list.delimiter.span();
                Edit {
                    start: self.source.end_of(span.open()),
                    end: self.source.start_of(span.close()),
                    text,
                }
            }
            None => self.remove_attribute(attr),
        };
        self.edits.push(edit);
    }
}
impl TestCfgEdits<'_> {
    fn remove_attribute(&self, attr: &Attribute) -> Edit {
        let mut start = self.source.start_of(attr.pound_token.span);
        let mut end = self.source.end_of(attr.bracket_token.span.close());
        let rest = &self.body[end..];
        end += rest.len() - rest.trim_start_matches([' ', '\t', '\r']).len();
        let line_start = self.body[..start].rfind('\n').map_or(0, |index| index + 1);
        if self.body[line_start..start].trim().is_empty()
            && self.body[end..].starts_with('\n')
        {
            start = line_start;
            end += 1;
        }
        Edit {
            start,
            end,
            text: String::new(),
        }
    }
}
fn rewrite(
    project: &Project,
    layout: &Layout,
    object: &Object,
    exposure: Exposure,
    external_bindings: &BTreeSet<&str>,
) -> Option<Rewritten> {
    let file = parse_file(&object.body).ok()?;
    let source = Source::new(&object.body);
    let mut edits = visibility_edits(&file, &source, exposure, &project.root_exports);
    let no_aliases = BTreeSet::new();
    let module_aliases = project.module_aliases.get(&object.name).unwrap_or(&no_aliases);
    edits
        .extend(
            path_edits(
                &file,
                &source,
                layout,
                &project.qualifiers,
                module_aliases,
                external_bindings,
            ),
        );
    if layout.is_hosted(&object.name) {
        let mut cfg = TestCfgEdits {
            source: &source,
            body: &object.body,
            edits: Vec::new(),
        };
        cfg.visit_file(&file);
        cfg.edits
            .retain(|attr| {
                !edits.iter().any(|edit| attr.start < edit.end && edit.start < attr.end)
            });
        edits.extend(cfg.edits);
    }
    Some(Rewritten {
        text: apply_edits(&object.body, edits),
        public: exposure == Public,
    })
}
fn leaf_name(module: &str) -> &str {
    module.rsplit("::").next().unwrap_or(module)
}
fn test_block(module: &str) -> String {
    format!("\n#[cfg(test)]\n#[path = \"test/{}.rs\"]\nmod tests;\n", leaf_name(module))
}
pub fn module_source(
    project: &Project,
    layout: &Layout,
    incoming: &BTreeMap<String, BTreeSet<String>>,
    object: &Object,
    entry: bool,
) -> ModuleSource {
    let (header, external_bindings) = use_block(project, layout, object);
    let exposure = exposure_of(
        incoming,
        object,
        entry || project.is_exported(&object.name),
    );
    let (body, public) = match rewrite(
        project,
        layout,
        object,
        exposure,
        &external_bindings,
    ) {
        Some(rewritten) => (rewritten.text, rewritten.public),
        None => (object.body.clone(), false),
    };
    let mut text = format!("{header}{body}\n");
    if let Some(module) = layout.module(&object.name) {
        if !layout.tests_in(module).is_empty() {
            text.push_str(&test_block(module));
        }
    }
    ModuleSource { text, public }
}
pub fn test_declarations(
    project: &Project,
    layout: &Layout,
    module: &str,
) -> Option<String> {
    let names = layout.tests_in(module);
    if names.is_empty() {
        return None;
    }
    let host = leaf_name(module);
    let mut text = String::new();
    for name in names {
        let leaf = leaf_name(layout.module(name)?);
        let gate = project.gates.get(name).map(String::as_str);
        text.push_str(&test_gate_attribute(gate));
        text.push_str(
            &format!("#[path = \"{host}/{leaf}.rs\"]\npub(crate) mod {leaf};\n"),
        );
    }
    Some(text)
}
#[cfg(test)]
#[path = "test/module.rs"]
mod tests;
