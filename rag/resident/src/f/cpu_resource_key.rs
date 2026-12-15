use crate::a::index_id::IndexId;
use crate::a::model_id::ModelId;
use crate::a::resource_key::ResourceKey;
use crate::a::resource_kind::ResourceKind;
use crate::e::resource_requirements::ResourceRequirements;
use std::option::Option::None;
use std::option::Option;

/// Key of the CPU resource serving `requirements`: `tok:<model>`, `enc:<model>`,
/// `index:<index>` or `scorer:<index>`; `None` for requirements no CPU resource serves.
pub(crate) fn cpu_resource_key(requirements: &ResourceRequirements) -> Option<ResourceKey> {
    let model = requirements.model.as_ref();
    let index = requirements.index.as_ref();
    match requirements.kind {
        Tokenizer | Normalizer => model.map(|m| format!("tok:{m}")),
        Encoder => model.map(|m| format!("enc:{m}")),
        Index => index.map(|i| format!("index:{i}")),
        Scorer => index.map(|i| format!("scorer:{i}")),
        _ => None,
    }
}
