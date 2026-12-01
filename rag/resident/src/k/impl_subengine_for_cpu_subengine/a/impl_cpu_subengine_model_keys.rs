use crate::j::cpu_subengine::CpuSubengine;
use crate::e::model_entry::ModelEntry;
use crate::a::model_id::ModelId;
use crate::a::resource_key_type::ResourceKey;
use crate::a::lock::lock;
use std::clone::Clone;
use std::iter::IntoIterator;
use std::iter::Iterator;
use std::option::Option::None;
use std::option::Option::Some;
use std::option::Option;
use std::vec::Vec;

impl CpuSubengine {
    pub(crate) fn model_keys(
        &self,
        model: Option<&ModelId>,
        key_of: fn(&ModelEntry) -> &ResourceKey,
    ) -> Vec<ResourceKey> {
        let entries = lock(&self.entries);
        match model {
            Some(m) => entries.get(m).map(|e| key_of(e).clone()).into_iter().collect(),
            None => entries.values().map(|e| key_of(e).clone()).collect(),
        }
    }
}
