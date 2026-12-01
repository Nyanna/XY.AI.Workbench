use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;
use crate::ir::ObjectTable;
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Module {
    pub name: String,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ObjectKind {
    Struct,
    Enum,
    Union,
    Trait,
    TypeAlias,
    Function,
    Const,
    Static,
    Macro,
    Impl,
}
impl ObjectKind {
    pub fn label(self) -> &'static str {
        match self {
            ObjectKind::Struct => "struct",
            ObjectKind::Enum => "enum",
            ObjectKind::Union => "union",
            ObjectKind::Trait => "trait",
            ObjectKind::TypeAlias => "type",
            ObjectKind::Function => "fn",
            ObjectKind::Const => "const",
            ObjectKind::Static => "static",
            ObjectKind::Macro => "macro",
            ObjectKind::Impl => "impl",
        }
    }
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Object {
    pub name: String,
    pub kind: ObjectKind,
    pub body: String,
    pub dependencies: Vec<String>,
}
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Manifest {
    pub package: Option<String>,
    pub edition: Option<String>,
    pub dependencies: String,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Project {
    pub root: PathBuf,
    pub modules: Vec<Module>,
    pub objects: ObjectTable,
    pub qualifiers: BTreeSet<String>,
    pub gates: BTreeMap<String, String>,
    pub aliases: BTreeMap<String, BTreeMap<String, String>>,
    pub module_aliases: BTreeMap<String, BTreeSet<String>>,
    pub members: BTreeMap<String, String>,
    pub manifest: Manifest,
}
impl Project {
    pub fn new(root: PathBuf) -> Self {
        Self {
            root,
            modules: Vec::new(),
            objects: ObjectTable::new(),
            qualifiers: BTreeSet::new(),
            gates: BTreeMap::new(),
            aliases: BTreeMap::new(),
            module_aliases: BTreeMap::new(),
            members: BTreeMap::new(),
            manifest: Manifest::default(),
        }
    }
}
#[cfg(test)]
#[path = "test/model.rs"]
mod tests;
