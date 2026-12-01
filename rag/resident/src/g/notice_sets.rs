use crate::f::idle_notice::IdleNotice;
use crate::a::resource_key_type::ResourceKey;
use crate::a::resource_kind::ResourceKind;
use std::collections::HashMap;

pub(crate) type NoticeSets = HashMap<ResourceKind, HashMap<ResourceKey, IdleNotice>>;
