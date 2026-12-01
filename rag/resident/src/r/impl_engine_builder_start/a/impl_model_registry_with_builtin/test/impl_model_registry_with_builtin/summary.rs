use crate::a::index_id::IndexId;
use crate::a::model_id::ModelId;
use crate::g::registration::Registration;
use crate::a::resource_kind::ResourceKind;
use std::iter::Iterator;
use std::option::Option;
use std::string::String;
use std::string::ToString;
use std::vec::Vec;

pub(crate) fn summary(
    regs: &[Registration],
) -> Vec<(ResourceKind, Option<String>, Option<String>)> {
    regs.iter()
        .map(|r| {
            (
                r.kind,
                r.model.as_ref().map(|m| m.as_str().to_string()),
                r.index.as_ref().map(|i| i.as_str().to_string()),
            )
        })
        .collect()
}
