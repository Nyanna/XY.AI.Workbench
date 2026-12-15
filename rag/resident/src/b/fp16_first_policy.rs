use crate::a::d_type_d::DTypeD;
use crate::a::resource_kind::ResourceKind;
use std::collections::HashMap;
use std::string::String;

/// FP16-first path policy of the GPU. BF16 is never chosen.
pub(crate) struct Fp16FirstPolicy {
    pub(crate) default_dtype: DTypeD,
    pub(crate) kernel_names: HashMap<ResourceKind, String>,
}
