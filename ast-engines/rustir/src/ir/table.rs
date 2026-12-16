use std::collections::BTreeMap;
use crate::ir::Object;
use crate::ir::ObjectKind::Enum;
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ObjectTable {
    objects: BTreeMap<String, Object>,
}
impl ObjectTable {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn insert(&mut self, object: Object) -> bool {
        if self.objects.contains_key(&object.name) {
            return false;
        }
        self.objects.insert(object.name.clone(), object);
        true
    }
    pub fn contains(&self, name: &str) -> bool {
        self.objects.contains_key(name)
    }
    pub fn get(&self, name: &str) -> Option<&Object> {
        self.objects.get(name)
    }
    pub(crate) fn variant_import<'a>(
        &self,
        path: &'a str,
    ) -> Option<(&'a str, &'a str)> {
        let (parent, variant) = variant_path(path)?;
        self.get(parent)
            .is_some_and(|object| object.kind == Enum)
            .then_some((parent, variant))
    }
    pub fn len(&self) -> usize {
        self.objects.len()
    }
    pub fn is_empty(&self) -> bool {
        self.objects.is_empty()
    }
    pub fn iter(&self) -> impl Iterator<Item = &Object> {
        self.objects.values()
    }
    pub fn set_dependencies(&mut self, name: &str, dependencies: Vec<String>) -> bool {
        match self.objects.get_mut(name) {
            Some(object) => {
                let own = object.name.clone();
                object.dependencies = dependencies;
                object.dependencies.retain(|dependency| *dependency != own);
                object.dependencies.sort();
                object.dependencies.dedup();
                true
            }
            None => false,
        }
    }
    pub fn add_dependencies<I>(&mut self, owner: &str, names: I) -> bool
    where
        I: IntoIterator<Item = String>,
    {
        match self.objects.get_mut(owner) {
            Some(object) => {
                object.dependencies.extend(names);
                true
            }
            None => false,
        }
    }
    pub fn resolve_dependencies(&mut self) {
        let known: BTreeMap<_, _> = self
            .objects
            .values()
            .map(|object| (object.name.clone(), object.kind))
            .collect();
        for object in self.objects.values_mut() {
            object
                .dependencies
                .retain(|dependency| {
                    *dependency != object.name
                        && (known.contains_key(dependency)
                            || variant_path(dependency)
                                .is_some_and(|(parent, _)| {
                                    known.get(parent) == Some(&Enum)
                                }))
                });
            object.dependencies.sort();
            object.dependencies.dedup();
        }
    }
}
fn variant_path(path: &str) -> Option<(&str, &str)> {
    let (parent, variant) = path.strip_prefix("crate::")?.split_once("::")?;
    (!variant.contains("::")).then_some((parent, variant))
}
#[cfg(test)]
#[path = "test/table.rs"]
mod tests;
