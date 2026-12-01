use crate::e::model_entry::ModelEntry;
use crate::a::resource_key_type::ResourceKey;

pub(crate) fn encoder_key_of(entry: &ModelEntry) -> &ResourceKey {
    &entry.encoder_key
}
